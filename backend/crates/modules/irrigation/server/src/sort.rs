use async_trait::async_trait;
use domain::{Id, organization::Organization};
use module_kit::{
    error::ServiceError,
    list::contributed_sort::{ObjectSort, ObjectSortSubquery},
};

pub const WATERING_STATUS: &str = "watering_status";
pub const LAST_WATERED: &str = "last_watered";
pub const CLUSTER: &str = "cluster";

/// Urgency, not the enum's declaration order.
pub struct WateringStatusSort;

#[async_trait]
impl ObjectSort for WateringStatusSort {
    fn name(&self) -> &'static str {
        WATERING_STATUS
    }

    async fn subquery(
        &self,
        _orgs: &[Id<Organization>],
    ) -> Result<ObjectSortSubquery, ServiceError> {
        // `unknown` has no branch: its NULL key puts it last in both directions,
        // together with the trees that have no state row.
        Ok(ObjectSortSubquery::new(|qb| {
            qb.push(
                "SELECT st.tree_id AS id, CASE st.watering_status \
                 WHEN 'bad' THEN 0 WHEN 'moderate' THEN 1 WHEN 'good' THEN 2 \
                 WHEN 'just_watered' THEN 3 END AS sort_key \
                 FROM irrigation_tree_states st",
            );
        }))
    }
}

pub struct LastWateredSort;

#[async_trait]
impl ObjectSort for LastWateredSort {
    fn name(&self) -> &'static str {
        LAST_WATERED
    }

    async fn subquery(
        &self,
        _orgs: &[Id<Organization>],
    ) -> Result<ObjectSortSubquery, ServiceError> {
        Ok(ObjectSortSubquery::new(|qb| {
            qb.push(
                "SELECT st.tree_id AS id, st.last_watered AS sort_key \
                 FROM irrigation_tree_states st",
            );
        }))
    }
}

/// By the cluster's name.
pub struct ClusterSort;

#[async_trait]
impl ObjectSort for ClusterSort {
    fn name(&self) -> &'static str {
        CLUSTER
    }

    async fn subquery(
        &self,
        _orgs: &[Id<Organization>],
    ) -> Result<ObjectSortSubquery, ServiceError> {
        Ok(ObjectSortSubquery::new(|qb| {
            qb.push(
                "SELECT st.tree_id AS id, c.name AS sort_key \
                 FROM irrigation_tree_states st JOIN irrigation_clusters c ON c.id = st.cluster_id",
            );
        }))
    }
}
