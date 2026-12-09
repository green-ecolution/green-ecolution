use std::sync::Arc;

use chrono::{DateTime, Utc};
use domain::{
    Id, RepositoryError,
    authorization::Visibility,
    event_bus::EventBus,
    module::ModuleKey,
    organization::Organization,
    shared::{coordinates::Coordinate, distance::Distance, pagination::Pagination},
};
use module_kit::{
    error::ServiceError,
    lifecycle::ObjectLifecycle,
    list::{AppliedFilters, contributed_sort::AppliedSort},
};
use trees_domain::{
    planting_year::PlantingYear,
    tree::{
        Tree, TreeDraft, TreeMarker, TreeReader, TreeSearchPage, TreeSearchQuery, TreeView,
        TreeViewWithDistance, TreeWriter,
    },
    tree_target,
};

use crate::error::TreesError;

/// A sort a task contributed, with its direction.
pub struct ContributedOrder {
    pub sort: AppliedSort,
    pub descending: bool,
}

/// The tree list and markers with the filters and sorts task modules
/// contribute; those are SQL of the request, so they cannot live on the
/// portable `TreeReader`.
#[async_trait::async_trait]
pub trait TreeSearch: Send + Sync {
    async fn view_search(
        &self,
        query: TreeSearchQuery,
        filters: AppliedFilters,
        order: Option<ContributedOrder>,
        pagination: Pagination,
    ) -> Result<TreeSearchPage, RepositoryError>;

    async fn view_markers(
        &self,
        query: TreeSearchQuery,
        filters: AppliedFilters,
    ) -> Result<Vec<TreeMarker>, RepositoryError>;
}

/// The single tree operation the plugin ingest needs from this service, so
/// its delete runs through the same lifecycle as a user's.
#[async_trait::async_trait]
pub trait TreeDeletion: Send + Sync {
    async fn delete(&self, id: Id<Tree>) -> Result<(), ServiceError>;
}

#[async_trait::async_trait]
impl TreeDeletion for TreeService {
    async fn delete(&self, id: Id<Tree>) -> Result<(), ServiceError> {
        Ok(TreeService::delete(self, id).await?)
    }
}

pub struct TreeService {
    reader: Arc<dyn TreeReader>,
    writer: Arc<dyn TreeWriter>,
    search: Arc<dyn TreeSearch>,
    lifecycle: ObjectLifecycle,
    event_bus: Arc<dyn EventBus>,
}

impl TreeService {
    pub fn new(
        reader: Arc<dyn TreeReader>,
        writer: Arc<dyn TreeWriter>,
        search: Arc<dyn TreeSearch>,
        lifecycle: ObjectLifecycle,
        event_bus: Arc<dyn EventBus>,
    ) -> Self {
        Self {
            reader,
            writer,
            search,
            lifecycle,
            event_bus,
        }
    }

    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn list(
        &self,
        query: TreeSearchQuery,
        filters: AppliedFilters,
        order: Option<ContributedOrder>,
        pagination: Pagination,
    ) -> Result<TreeSearchPage, TreesError> {
        Ok(self
            .search
            .view_search(query, filters, order, pagination)
            .await?)
    }

    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn markers(
        &self,
        query: TreeSearchQuery,
        filters: AppliedFilters,
    ) -> Result<Vec<TreeMarker>, TreesError> {
        Ok(self.search.view_markers(query, filters).await?)
    }

    #[tracing::instrument(level = "debug", skip_all, fields(tree.id = %id))]
    pub async fn get(&self, id: Id<Tree>) -> Result<TreeView, TreesError> {
        Ok(self.reader.view_by_id(id).await?)
    }

    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn create(&self, draft: TreeDraft) -> Result<TreeView, TreesError> {
        let tree = self.writer.save_new(draft).await?;
        self.get(tree.id).await
    }

    #[tracing::instrument(level = "debug", skip_all, fields(tree.id = %id))]
    pub async fn replace(
        &self,
        id: Id<Tree>,
        draft: TreeDraft,
        now: DateTime<Utc>,
    ) -> Result<TreeView, TreesError> {
        let mut tree = self.reader.by_id(id).await?;
        // A measured tree must stay planted; the sensor has to be released first.
        if draft.planting_year.is_future(now)
            && self.reader.view_by_id(id).await?.sensor_id.is_some()
        {
            return Err(TreesError::NotYetPlanted);
        }
        let events = tree.replace_details(
            draft.species,
            draft.tree_number,
            draft.planting_year,
            draft.coordinate,
            draft.description,
            draft.provenance,
        );
        self.writer.save(&tree).await?;
        self.event_bus.publish_all(events).await;
        self.get(id).await
    }

    /// The tasks built on trees take part before the row goes; the core frees
    /// the sensor after it.
    #[tracing::instrument(level = "debug", skip_all, fields(tree.id = %id))]
    pub async fn delete(&self, id: Id<Tree>) -> Result<(), TreesError> {
        let owner = self.reader.by_id(id).await?.organization_id();
        let writer = self.writer.clone();
        self.lifecycle
            .delete(&tree_target(id), owner, None, move || async move {
                writer.delete(id).await.map_err(ServiceError::from)
            })
            .await?;
        Ok(())
    }

    /// An attached sensor moves along, since a sensor and its target must
    /// share an organization.
    #[tracing::instrument(level = "debug", skip_all, fields(tree.id = %id))]
    pub async fn transfer(&self, id: Id<Tree>, to: Id<Organization>) -> Result<(), TreesError> {
        self.transfer_as(id, to, None).await
    }

    /// `initiator` is the task that started the transfer and is not asked about it.
    pub async fn transfer_as(
        &self,
        id: Id<Tree>,
        to: Id<Organization>,
        initiator: Option<&ModuleKey>,
    ) -> Result<(), TreesError> {
        let mut tree = self.reader.by_id(id).await?;
        let owner = tree.organization_id();
        let writer = self.writer.clone();
        self.lifecycle
            .transfer(&tree_target(id), owner, to, initiator, move || async move {
                tree.transfer_to(to);
                writer.save(&tree).await.map_err(ServiceError::from)
            })
            .await?;
        Ok(())
    }

    /// Asks the tasks as `transfer_as` would, without moving the tree.
    pub async fn check_transfer_as(
        &self,
        id: Id<Tree>,
        to: Id<Organization>,
        initiator: Option<&ModuleKey>,
    ) -> Result<(), TreesError> {
        let owner = self.reader.by_id(id).await?.organization_id();
        self.lifecycle
            .check_transfer(&tree_target(id), owner, to, initiator)
            .await?;
        Ok(())
    }

    #[tracing::instrument(level = "debug", skip_all, fields(query.limit = limit))]
    pub async fn nearest(
        &self,
        coord: Coordinate,
        radius: Distance,
        limit: u32,
        visible: Visibility,
    ) -> Result<Vec<TreeViewWithDistance>, TreesError> {
        Ok(self
            .reader
            .view_nearest(coord, radius, limit, visible)
            .await?)
    }

    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn planting_years(
        &self,
        visible: Visibility,
    ) -> Result<Vec<PlantingYear>, TreesError> {
        Ok(self.reader.distinct_planting_years(visible).await?)
    }
}

#[cfg(test)]
pub(crate) mod fakes {
    use std::sync::Mutex;

    use chrono::Utc;
    use domain::shared::pagination::{Page, SearchPage};
    use trees_domain::tree::TreeSnapshot;
    use uuid::Uuid;

    use super::*;

    /// Trees in memory; `sensor` marks the trees that carry one.
    #[derive(Default)]
    pub struct Store {
        pub trees: Mutex<Vec<Tree>>,
        pub sensor: Mutex<Vec<Id<Tree>>>,
        pub writes: Mutex<usize>,
    }

    pub fn tree(org: Id<Organization>) -> Tree {
        Tree::reconstitute(TreeSnapshot {
            id: Uuid::now_v7(),
            planting_year: 2015,
            species: "Tilia".into(),
            tree_number: "T-1".into(),
            latitude: 54.79,
            longitude: 9.44,
            description: None,
            provider: None,
            additional_info: None,
            organization_id: org.value(),
        })
    }

    fn view(tree: &Tree, sensor: bool) -> TreeView {
        TreeView {
            id: tree.id.value(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            sensor_id: sensor.then(|| "eui-1".to_owned()),
            planting_year: tree.planting_year.year(),
            species: tree.species.as_str().to_owned(),
            tree_number: tree.tree_number.as_str().to_owned(),
            latitude: tree.coordinate.latitude(),
            longitude: tree.coordinate.longitude(),
            description: tree.description.clone(),
            provider: None,
            additional_info: None,
            organization_id: tree.organization_id().value(),
        }
    }

    impl Store {
        pub fn with(trees: &[&Tree]) -> Self {
            let store = Self::default();
            store
                .trees
                .lock()
                .unwrap()
                .extend(trees.iter().map(|t| (*t).clone()));
            store
        }
    }

    #[async_trait::async_trait]
    impl TreeReader for Store {
        async fn by_id(&self, id: Id<Tree>) -> Result<Tree, RepositoryError> {
            self.trees
                .lock()
                .unwrap()
                .iter()
                .find(|t| t.id == id)
                .cloned()
                .ok_or(RepositoryError::NotFound)
        }
        async fn by_ids(&self, ids: &[Id<Tree>]) -> Result<Vec<Tree>, RepositoryError> {
            Ok(self
                .trees
                .lock()
                .unwrap()
                .iter()
                .filter(|t| ids.contains(&t.id))
                .cloned()
                .collect())
        }
        async fn view_by_id(&self, id: Id<Tree>) -> Result<TreeView, RepositoryError> {
            let tree = self.by_id(id).await?;
            Ok(view(&tree, self.sensor.lock().unwrap().contains(&id)))
        }
        async fn view_by_ids(&self, _: &[Id<Tree>]) -> Result<Vec<TreeView>, RepositoryError> {
            unimplemented!()
        }
        async fn view_search(
            &self,
            _: TreeSearchQuery,
            _: Pagination,
        ) -> Result<TreeSearchPage, RepositoryError> {
            unimplemented!()
        }
        async fn view_nearest(
            &self,
            _: Coordinate,
            _: Distance,
            _: u32,
            _: Visibility,
        ) -> Result<Vec<TreeViewWithDistance>, RepositoryError> {
            unimplemented!()
        }
        async fn find_nearest(
            &self,
            _: Coordinate,
            _: Distance,
        ) -> Result<Option<Tree>, RepositoryError> {
            unimplemented!()
        }
        async fn view_markers(
            &self,
            _: TreeSearchQuery,
        ) -> Result<Vec<TreeMarker>, RepositoryError> {
            unimplemented!()
        }
        async fn distinct_planting_years(
            &self,
            _: Visibility,
        ) -> Result<Vec<PlantingYear>, RepositoryError> {
            unimplemented!()
        }
    }

    #[async_trait::async_trait]
    impl TreeWriter for Store {
        async fn save_new(&self, draft: TreeDraft) -> Result<Tree, RepositoryError> {
            let tree = Tree::reconstitute(TreeSnapshot {
                id: Uuid::now_v7(),
                planting_year: draft.planting_year.year() as i32,
                species: draft.species.as_str().to_owned(),
                tree_number: draft.tree_number.as_str().to_owned(),
                latitude: draft.coordinate.latitude(),
                longitude: draft.coordinate.longitude(),
                description: draft.description,
                provider: draft.provenance.provider().map(|p| p.as_str().to_owned()),
                additional_info: draft.provenance.additional_info().cloned(),
                organization_id: draft.organization_id.value(),
            });
            self.trees.lock().unwrap().push(tree.clone());
            Ok(tree)
        }
        async fn save(&self, tree: &Tree) -> Result<(), RepositoryError> {
            *self.writes.lock().unwrap() += 1;
            let mut trees = self.trees.lock().unwrap();
            let slot = trees
                .iter_mut()
                .find(|t| t.id == tree.id)
                .ok_or(RepositoryError::NotFound)?;
            *slot = tree.clone();
            Ok(())
        }
        async fn delete(&self, id: Id<Tree>) -> Result<(), RepositoryError> {
            *self.writes.lock().unwrap() += 1;
            let mut trees = self.trees.lock().unwrap();
            let before = trees.len();
            trees.retain(|t| t.id != id);
            if trees.len() == before {
                return Err(RepositoryError::NotFound);
            }
            Ok(())
        }
    }

    #[async_trait::async_trait]
    impl TreeSearch for Store {
        async fn view_search(
            &self,
            _: TreeSearchQuery,
            _: AppliedFilters,
            _: Option<ContributedOrder>,
            _: Pagination,
        ) -> Result<TreeSearchPage, RepositoryError> {
            Ok(SearchPage {
                page: Page {
                    items: Vec::new(),
                    total: 0,
                },
                total_unfiltered: 0,
            })
        }
        async fn view_markers(
            &self,
            _: TreeSearchQuery,
            _: AppliedFilters,
        ) -> Result<Vec<TreeMarker>, RepositoryError> {
            Ok(Vec::new())
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::Datelike;
    use domain::{events::DomainEvent, shared::provenance::Provenance};
    use module_kit::{
        events::NoopEventBus,
        fakes::{FakeActivation, FakeTargets, TargetCall},
        lifecycle::ParticipantRegistry,
    };
    use trees_domain::{
        events::TreeRelocated,
        values::{Species, TreeNumber},
    };

    use super::{
        fakes::{Store, tree},
        *,
    };

    #[derive(Default)]
    struct Recorded(std::sync::Mutex<Vec<DomainEvent>>);

    #[async_trait::async_trait]
    impl EventBus for Recorded {
        async fn publish(&self, event: DomainEvent) {
            self.0.lock().unwrap().push(event);
        }
    }

    fn service(store: &Arc<Store>, bus: Arc<dyn EventBus>) -> (TreeService, Arc<FakeTargets>) {
        let targets = Arc::new(FakeTargets::default());
        let lifecycle = ObjectLifecycle::new(
            targets.clone(),
            Arc::new(FakeActivation::default()),
            ParticipantRegistry::installed(Vec::new()),
            crate::key(),
        );
        (
            TreeService::new(store.clone(), store.clone(), store.clone(), lifecycle, bus),
            targets,
        )
    }

    fn draft(tree: &Tree, planting_year: u32, coordinate: Coordinate) -> TreeDraft {
        TreeDraft {
            planting_year: PlantingYear::reconstitute(planting_year),
            species: Species::new("Quercus").unwrap(),
            tree_number: TreeNumber::new("T-2").unwrap(),
            coordinate,
            description: None,
            provenance: Provenance::new(None, None),
            organization_id: tree.organization_id(),
        }
    }

    #[tokio::test]
    async fn delete_hands_the_tree_to_the_core_after_deleting_it() {
        let t = tree(Id::new_v7());
        let store = Arc::new(Store::with(&[&t]));
        let (service, targets) = service(&store, Arc::new(NoopEventBus));

        service.delete(t.id).await.unwrap();

        assert!(store.trees.lock().unwrap().is_empty());
        assert_eq!(
            targets.calls(),
            vec![TargetCall::Deleted(tree_target(t.id))]
        );
    }

    #[tokio::test]
    async fn transfer_hands_the_tree_to_the_core_after_saving_it() {
        let t = tree(Id::new_v7());
        let store = Arc::new(Store::with(&[&t]));
        let (service, targets) = service(&store, Arc::new(NoopEventBus));
        let org = Id::new_v7();

        service.transfer(t.id, org).await.unwrap();

        assert_eq!(store.trees.lock().unwrap()[0].organization_id(), org);
        assert_eq!(
            targets.calls(),
            vec![TargetCall::Transferred(tree_target(t.id), org)]
        );
    }

    #[tokio::test]
    async fn a_measured_tree_cannot_move_its_planting_year_into_the_future() {
        let t = tree(Id::new_v7());
        let store = Arc::new(Store::with(&[&t]));
        store.sensor.lock().unwrap().push(t.id);
        let (service, _) = service(&store, Arc::new(NoopEventBus));
        let next_year = Utc::now().year() as u32 + 1;

        let err = service
            .replace(t.id, draft(&t, next_year, t.coordinate), Utc::now())
            .await
            .unwrap_err();

        assert!(matches!(err, TreesError::NotYetPlanted));
        assert_eq!(*store.writes.lock().unwrap(), 0);
    }

    #[tokio::test]
    async fn moving_a_tree_publishes_its_relocation() {
        let t = tree(Id::new_v7());
        let store = Arc::new(Store::with(&[&t]));
        let bus = Arc::new(Recorded::default());
        let (service, _) = service(&store, bus.clone());

        service
            .replace(
                t.id,
                draft(&t, 2015, Coordinate::new(54.8, 9.45).unwrap()),
                Utc::now(),
            )
            .await
            .unwrap();

        let events = bus.0.lock().unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(
            TreeRelocated::from_domain(&events[0]),
            Some(&TreeRelocated { tree_id: t.id })
        );
    }

    #[tokio::test]
    async fn creating_a_tree_publishes_nothing() {
        let t = tree(Id::new_v7());
        let store = Arc::new(Store::default());
        let bus = Arc::new(Recorded::default());
        let (service, _) = service(&store, bus.clone());

        service.create(draft(&t, 2015, t.coordinate)).await.unwrap();

        assert!(bus.0.lock().unwrap().is_empty());
    }
}
