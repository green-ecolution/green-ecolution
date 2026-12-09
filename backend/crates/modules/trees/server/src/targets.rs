//! Trees as targets the core can point at.

use std::{collections::HashMap, sync::Arc};

use chrono::Utc;
use domain::{
    Id, RepositoryError,
    organization::Organization,
    shared::coordinates::Coordinate,
    target::{TargetCatalog, TargetError, TargetKindSpec, TargetPurpose, TargetRef},
};
use trees_domain::{
    TREE_KIND, is_tree,
    tree::{Tree, TreeReader},
    tree_target,
};

use crate::{error::NOT_YET_PLANTED, resources};

const KINDS: [TargetKindSpec; 1] = [TargetKindSpec {
    kind: TREE_KIND,
    accepts_sensors: true,
    commentable: false,
    resource: resources::TREE,
}];

pub struct TreeTargets {
    trees: Arc<dyn TreeReader>,
}

impl TreeTargets {
    pub fn new(trees: Arc<dyn TreeReader>) -> Self {
        Self { trees }
    }

    async fn trees_of(&self, targets: &[TargetRef]) -> Result<Vec<Tree>, RepositoryError> {
        let ids: Vec<Id<Tree>> = targets
            .iter()
            .filter(|t| is_tree(t))
            .map(|t| Id::new(t.id))
            .collect();
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        self.trees.by_ids(&ids).await
    }
}

#[async_trait::async_trait]
impl TargetCatalog for TreeTargets {
    fn kinds(&self) -> &'static [TargetKindSpec] {
        &KINDS
    }

    async fn admit(
        &self,
        target: &TargetRef,
        purpose: TargetPurpose,
    ) -> Result<Id<Organization>, TargetError> {
        if !is_tree(target) {
            return Err(TargetError::NotFound);
        }
        let tree = match self.trees.by_id(Id::new(target.id)).await {
            Ok(tree) => tree,
            Err(RepositoryError::NotFound) => return Err(TargetError::NotFound),
            Err(e) => return Err(TargetError::Repository(e)),
        };
        if purpose == TargetPurpose::Sensor && tree.planting_year.is_future(Utc::now()) {
            return Err(TargetError::Refused {
                code: NOT_YET_PLANTED,
                message: "a tree that is not planted yet cannot carry a sensor".into(),
            });
        }
        Ok(tree.organization_id())
    }

    async fn locate(
        &self,
        targets: &[TargetRef],
    ) -> Result<HashMap<TargetRef, Coordinate>, RepositoryError> {
        Ok(self
            .trees_of(targets)
            .await?
            .into_iter()
            .map(|tree| (tree_target(tree.id), tree.coordinate))
            .collect())
    }

    async fn label(
        &self,
        targets: &[TargetRef],
    ) -> Result<HashMap<TargetRef, String>, RepositoryError> {
        Ok(self
            .trees_of(targets)
            .await?
            .into_iter()
            .map(|tree| (tree_target(tree.id), tree.tree_number.as_str().to_owned()))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use async_trait::async_trait;
    use chrono::Datelike;
    use domain::{
        authorization::Visibility,
        shared::{distance::Distance, pagination::Pagination},
    };
    use trees_domain::{
        planting_year::PlantingYear,
        tree::{
            TreeMarker, TreeSearchPage, TreeSearchQuery, TreeSnapshot, TreeView,
            TreeViewWithDistance,
        },
    };
    use uuid::Uuid;

    use super::*;

    fn tree(number: &str, planting_year: i32) -> Tree {
        Tree::reconstitute(TreeSnapshot {
            id: Uuid::now_v7(),
            planting_year,
            species: "Tilia".into(),
            tree_number: number.into(),
            latitude: 54.79,
            longitude: 9.44,
            description: None,
            provider: None,
            additional_info: None,
            organization_id: Uuid::now_v7(),
        })
    }

    struct Trees(Vec<Tree>);

    #[async_trait]
    impl TreeReader for Trees {
        async fn by_id(&self, id: Id<Tree>) -> Result<Tree, RepositoryError> {
            self.0
                .iter()
                .find(|t| t.id == id)
                .cloned()
                .ok_or(RepositoryError::NotFound)
        }
        async fn by_ids(&self, ids: &[Id<Tree>]) -> Result<Vec<Tree>, RepositoryError> {
            Ok(self
                .0
                .iter()
                .filter(|t| ids.contains(&t.id))
                .cloned()
                .collect())
        }
        async fn view_by_id(&self, _: Id<Tree>) -> Result<TreeView, RepositoryError> {
            unimplemented!()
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

    fn catalog(trees: Vec<Tree>) -> TreeTargets {
        TreeTargets::new(Arc::new(Trees(trees)))
    }

    #[tokio::test]
    async fn admit_returns_the_organization_of_the_tree() {
        let t = tree("T-1", 2015);
        let org = t.organization_id();
        let id = t.id;
        let got = catalog(vec![t])
            .admit(&tree_target(id), TargetPurpose::Sensor)
            .await
            .unwrap();
        assert_eq!(got, org);
    }

    #[tokio::test]
    async fn a_tree_not_planted_yet_refuses_a_sensor() {
        let t = tree("T-1", Utc::now().year() + 1);
        let id = t.id;
        let err = catalog(vec![t])
            .admit(&tree_target(id), TargetPurpose::Sensor)
            .await
            .unwrap_err();
        assert!(matches!(
            err,
            TargetError::Refused {
                code: "trees.tree.not_yet_planted",
                ..
            }
        ));
    }

    #[tokio::test]
    async fn admit_rejects_a_tree_under_another_module_key() {
        let t = tree("T-1", 2015);
        let foreign = TargetRef::new("irrigation", TREE_KIND, t.id.value()).unwrap();
        let err = catalog(vec![t])
            .admit(&foreign, TargetPurpose::Sensor)
            .await
            .unwrap_err();
        assert!(matches!(err, TargetError::NotFound));
    }

    #[tokio::test]
    async fn the_sensor_label_is_the_tree_number() {
        let t = tree("FL-12", 2015);
        let target = tree_target(t.id);
        let c = catalog(vec![t]);
        let labels = c.label(std::slice::from_ref(&target)).await.unwrap();
        assert_eq!(labels[&target], "FL-12");
        assert_eq!(
            c.locate(std::slice::from_ref(&target)).await.unwrap().len(),
            1
        );
    }

    #[test]
    fn trees_take_sensors_but_no_comments() {
        let spec = KINDS.iter().find(|k| k.kind == TREE_KIND).unwrap();
        assert!(spec.allows(TargetPurpose::Sensor));
        assert!(!spec.allows(TargetPurpose::Comment));
    }
}
