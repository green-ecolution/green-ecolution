use std::sync::Arc;

use bins_domain::{
    bin::{Bin, BinDraft, BinReader, BinSearchQuery, BinUpdate, BinView, BinWriter},
    bin_target,
};
use domain::{
    Id, RawId, RepositoryError,
    organization::Organization,
    shared::pagination::{Pagination, SearchPage},
};
use module_kit::{error::ServiceError, lifecycle::ObjectLifecycle, list::AppliedFilters};

use crate::error::BinsError;

/// The bin list with the filters task modules contribute; those are SQL of
/// the request, so the list cannot live on the portable `BinReader`.
#[async_trait::async_trait]
pub trait BinSearch: Send + Sync {
    /// `orgs` are the organizations the caller may list bins of; none means none.
    async fn view_search(
        &self,
        query: BinSearchQuery,
        orgs: Vec<RawId>,
        filters: AppliedFilters,
        pagination: Pagination,
    ) -> Result<SearchPage<BinView>, RepositoryError>;
}

pub struct BinService {
    reader: Arc<dyn BinReader>,
    writer: Arc<dyn BinWriter>,
    search: Arc<dyn BinSearch>,
    lifecycle: ObjectLifecycle,
}

impl BinService {
    pub fn new(
        reader: Arc<dyn BinReader>,
        writer: Arc<dyn BinWriter>,
        search: Arc<dyn BinSearch>,
        lifecycle: ObjectLifecycle,
    ) -> Self {
        Self {
            reader,
            writer,
            search,
            lifecycle,
        }
    }

    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn list(
        &self,
        query: BinSearchQuery,
        visible: Vec<RawId>,
        filters: AppliedFilters,
        pagination: Pagination,
    ) -> Result<SearchPage<BinView>, BinsError> {
        let orgs = match query.organization_id {
            Some(requested) => visible
                .into_iter()
                .filter(|org| *org == requested.value())
                .collect(),
            None => visible,
        };
        Ok(self
            .search
            .view_search(query, orgs, filters, pagination)
            .await?)
    }

    #[tracing::instrument(level = "debug", skip_all, fields(bin.id = %id))]
    pub async fn get(&self, id: Id<Bin>) -> Result<BinView, BinsError> {
        Ok(self.reader.view_by_id(id).await?)
    }

    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn create(&self, draft: BinDraft) -> Result<BinView, BinsError> {
        let bin = self.writer.save_new(draft).await.map_err(number_taken)?;
        self.get(bin.id).await
    }

    #[tracing::instrument(level = "debug", skip_all, fields(bin.id = %id))]
    pub async fn update(&self, id: Id<Bin>, update: BinUpdate) -> Result<BinView, BinsError> {
        let mut bin = self.reader.by_id(id).await?;
        bin.replace_details(update);
        self.writer.save(&bin).await.map_err(number_taken)?;
        self.get(id).await
    }

    /// The tasks built on bins take part before the row goes; the core frees
    /// the sensor and drops the comments after it.
    #[tracing::instrument(level = "debug", skip_all, fields(bin.id = %id))]
    pub async fn delete(&self, id: Id<Bin>) -> Result<(), BinsError> {
        let owner = self.reader.by_id(id).await?.organization_id();
        let writer = self.writer.clone();
        self.lifecycle
            .delete(&bin_target(id), owner, None, move || async move {
                writer.delete(id).await.map_err(ServiceError::from)
            })
            .await?;
        Ok(())
    }

    /// An attached sensor moves along, since a sensor and its target must
    /// share an organization.
    #[tracing::instrument(level = "debug", skip_all, fields(bin.id = %id))]
    pub async fn transfer(&self, id: Id<Bin>, to: Id<Organization>) -> Result<(), BinsError> {
        let mut bin = self.reader.by_id(id).await?;
        let owner = bin.organization_id();
        let writer = self.writer.clone();
        self.lifecycle
            .transfer(&bin_target(id), owner, to, None, move || async move {
                bin.transfer_to(to);
                writer
                    .save(&bin)
                    .await
                    .map_err(|e| ServiceError::from(number_taken(e)))
            })
            .await?;
        Ok(())
    }
}

fn number_taken(e: RepositoryError) -> BinsError {
    match e {
        RepositoryError::AlreadyExists(_) => BinsError::NumberTaken,
        e => e.into(),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use bins_domain::bin::BinSnapshot;
    use domain::shared::pagination::Page;
    use module_kit::{
        fakes::{FakeActivation, FakeTargets, TargetCall},
        lifecycle::ParticipantRegistry,
    };
    use uuid::Uuid;

    use super::*;

    /// Records how many core lifecycle calls had happened when each write ran.
    struct Store {
        bins: Mutex<Vec<Bin>>,
        targets: Arc<FakeTargets>,
        calls_at_write: Mutex<Vec<usize>>,
        taken: bool,
    }

    impl Store {
        fn record_write(&self) {
            self.calls_at_write
                .lock()
                .unwrap()
                .push(self.targets.calls().len());
        }
    }

    #[async_trait::async_trait]
    impl BinReader for Store {
        async fn by_id(&self, id: Id<Bin>) -> Result<Bin, RepositoryError> {
            self.bins
                .lock()
                .unwrap()
                .iter()
                .find(|b| b.id == id)
                .cloned()
                .ok_or(RepositoryError::NotFound)
        }
        async fn by_ids(&self, _ids: &[Id<Bin>]) -> Result<Vec<Bin>, RepositoryError> {
            unimplemented!()
        }
        async fn view_by_id(&self, _id: Id<Bin>) -> Result<BinView, RepositoryError> {
            unimplemented!()
        }
    }

    #[async_trait::async_trait]
    impl BinWriter for Store {
        async fn save_new(&self, _draft: BinDraft) -> Result<Bin, RepositoryError> {
            unimplemented!()
        }
        async fn save(&self, bin: &Bin) -> Result<(), RepositoryError> {
            if self.taken {
                return Err(RepositoryError::AlreadyExists("number".into()));
            }
            self.record_write();
            let mut bins = self.bins.lock().unwrap();
            if let Some(slot) = bins.iter_mut().find(|b| b.id == bin.id) {
                *slot = bin.clone();
            }
            Ok(())
        }
        async fn delete(&self, id: Id<Bin>) -> Result<(), RepositoryError> {
            self.record_write();
            self.bins.lock().unwrap().retain(|b| b.id != id);
            Ok(())
        }
    }

    #[async_trait::async_trait]
    impl BinSearch for Store {
        async fn view_search(
            &self,
            _query: BinSearchQuery,
            _orgs: Vec<RawId>,
            _filters: AppliedFilters,
            _pagination: Pagination,
        ) -> Result<SearchPage<BinView>, RepositoryError> {
            unimplemented!()
        }
    }

    fn bin() -> Bin {
        Bin::reconstitute(BinSnapshot {
            id: Uuid::now_v7(),
            number: "AB-1".into(),
            latitude: 54.78,
            longitude: 9.43,
            volume_liters: 240.0,
            depth_cm: 100,
            organization_id: Uuid::now_v7(),
            provider: None,
            additional_informations: None,
        })
        .unwrap()
    }

    fn service(bin: &Bin, taken: bool) -> (BinService, Arc<Store>, Arc<FakeTargets>) {
        let targets = Arc::new(FakeTargets::default());
        let store = Arc::new(Store {
            bins: Mutex::new(vec![bin.clone()]),
            targets: targets.clone(),
            calls_at_write: Mutex::new(Vec::new()),
            taken,
        });
        let lifecycle = ObjectLifecycle::new(
            targets.clone(),
            Arc::new(FakeActivation::default()),
            ParticipantRegistry::installed(Vec::new()),
            crate::key(),
        );
        let service = BinService::new(store.clone(), store.clone(), store.clone(), lifecycle);
        (service, store, targets)
    }

    #[tokio::test]
    async fn delete_hands_the_bin_to_the_core_after_deleting_it() {
        let bin = bin();
        let (service, store, targets) = service(&bin, false);

        service.delete(bin.id).await.unwrap();

        assert_eq!(*store.calls_at_write.lock().unwrap(), vec![0]);
        assert_eq!(
            targets.calls(),
            vec![TargetCall::Deleted(bin_target(bin.id))]
        );
    }

    #[tokio::test]
    async fn transfer_hands_the_bin_to_the_core_after_saving_it() {
        let bin = bin();
        let (service, store, targets) = service(&bin, false);
        let org = Id::new_v7();

        service.transfer(bin.id, org).await.unwrap();

        assert_eq!(*store.calls_at_write.lock().unwrap(), vec![0]);
        assert_eq!(
            store.bins.lock().unwrap()[0].organization_id(),
            org,
            "the bin moved"
        );
        assert_eq!(
            targets.calls(),
            vec![TargetCall::Transferred(bin_target(bin.id), org)]
        );
    }

    #[tokio::test]
    async fn a_transfer_onto_a_taken_number_is_a_conflict_and_the_core_is_not_told() {
        let bin = bin();
        let (service, _store, targets) = service(&bin, true);

        let err = service.transfer(bin.id, Id::new_v7()).await.unwrap_err();

        assert_eq!(ServiceError::from(err).code(), "bins.bin.number_taken");
        assert!(targets.calls().is_empty());
    }

    #[tokio::test]
    async fn the_list_narrows_to_the_requested_organization() {
        struct Orgs(Mutex<Vec<RawId>>);
        #[async_trait::async_trait]
        impl BinSearch for Orgs {
            async fn view_search(
                &self,
                _query: BinSearchQuery,
                orgs: Vec<RawId>,
                _filters: AppliedFilters,
                _pagination: Pagination,
            ) -> Result<SearchPage<BinView>, RepositoryError> {
                *self.0.lock().unwrap() = orgs;
                Ok(SearchPage {
                    page: Page {
                        items: Vec::new(),
                        total: 0,
                    },
                    total_unfiltered: 0,
                })
            }
        }
        let bin = bin();
        let (_, store, targets) = service(&bin, false);
        let seen = Arc::new(Orgs(Mutex::new(Vec::new())));
        let service = BinService::new(
            store.clone(),
            store,
            seen.clone(),
            ObjectLifecycle::new(
                targets,
                Arc::new(FakeActivation::default()),
                ParticipantRegistry::installed(Vec::new()),
                crate::key(),
            ),
        );
        let (a, b) = (Uuid::now_v7(), Uuid::now_v7());

        let query = |org: Option<RawId>| BinSearchQuery {
            organization_id: org.map(Id::new),
            ..Default::default()
        };
        service
            .list(
                query(Some(b)),
                vec![a, b],
                AppliedFilters::default(),
                Pagination::default(),
            )
            .await
            .unwrap();
        assert_eq!(*seen.0.lock().unwrap(), [b]);

        service
            .list(
                query(Some(Uuid::now_v7())),
                vec![a, b],
                AppliedFilters::default(),
                Pagination::default(),
            )
            .await
            .unwrap();
        assert!(seen.0.lock().unwrap().is_empty());
    }

    #[test]
    fn a_unique_violation_is_a_taken_number() {
        assert!(matches!(
            number_taken(RepositoryError::AlreadyExists("x".into())),
            BinsError::NumberTaken
        ));
        assert!(matches!(
            number_taken(RepositoryError::NotFound),
            BinsError::Core(_)
        ));
    }
}
