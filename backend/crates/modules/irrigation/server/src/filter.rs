use std::collections::BTreeSet;

use async_trait::async_trait;
use domain::{Id, organization::Organization, shared::error::ValidationError};
use irrigation_domain::watering_status::WateringStatus;
use module_kit::{
    error::ServiceError,
    list::contributed::{ObjectFilter, ObjectSubquery},
};
use serde::{Deserialize, de::IntoDeserializer};
use uuid::Uuid;

use crate::http::dto::WateringStatus as WateringStatusParam;

pub const WATERING_STATUS: &str = "watering_status";
pub const CLUSTER: &str = "cluster";

fn parse_status(value: &str) -> Result<WateringStatus, ServiceError> {
    let parsed: Result<WateringStatusParam, serde::de::value::Error> =
        WateringStatusParam::deserialize(value.into_deserializer());
    parsed.map(Into::into).map_err(|_| {
        ValidationError::InvalidFormat {
            field: "irrigation.watering_status",
            reason: format!("{value:?} is none of good, moderate, bad, just_watered, unknown"),
        }
        .into()
    })
}

/// A tree without a state row counts as `unknown`.
pub struct WateringStatusFilter;

#[async_trait]
impl ObjectFilter for WateringStatusFilter {
    fn name(&self) -> &'static str {
        WATERING_STATUS
    }

    async fn subquery(
        &self,
        values: &[String],
        orgs: &[Id<Organization>],
    ) -> Result<ObjectSubquery, ServiceError> {
        let statuses = values
            .iter()
            .map(|value| parse_status(value))
            .collect::<Result<Vec<_>, _>>()?;
        let with_unknown = statuses.contains(&WateringStatus::Unknown);
        let orgs: Vec<Uuid> = orgs.iter().map(Id::value).collect();
        Ok(ObjectSubquery::new(move |qb| {
            qb.push(
                "SELECT st.tree_id FROM irrigation_tree_states st WHERE st.watering_status = ANY(",
            )
            .push_bind(statuses.clone())
            .push(")");
            if with_unknown {
                qb.push(
                    " UNION ALL SELECT tr.id FROM trees tr \
                     WHERE NOT EXISTS (SELECT 1 FROM irrigation_tree_states st WHERE st.tree_id = tr.id) \
                       AND tr.organization_id = ANY(",
                )
                .push_bind(orgs.clone())
                .push(")");
            }
        }))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ClusterValue {
    Of(Uuid),
    Any,
    None,
}

fn parse_cluster(value: &str) -> Result<ClusterValue, ServiceError> {
    match value {
        "any" => Ok(ClusterValue::Any),
        "none" => Ok(ClusterValue::None),
        _ => Uuid::parse_str(value).map(ClusterValue::Of).map_err(|_| {
            ValidationError::InvalidFormat {
                field: "irrigation.cluster",
                reason: format!("{value:?} is neither a cluster id nor any or none"),
            }
            .into()
        }),
    }
}

/// `none` matches trees without a state row as well as rows outside any cluster.
pub struct ClusterFilter;

#[async_trait]
impl ObjectFilter for ClusterFilter {
    fn name(&self) -> &'static str {
        CLUSTER
    }

    async fn subquery(
        &self,
        values: &[String],
        orgs: &[Id<Organization>],
    ) -> Result<ObjectSubquery, ServiceError> {
        let wanted = values
            .iter()
            .map(|value| parse_cluster(value))
            .collect::<Result<BTreeSet<_>, _>>()?;
        let clusters: Vec<Uuid> = wanted
            .iter()
            .filter_map(|value| match value {
                ClusterValue::Of(id) => Some(*id),
                _ => None,
            })
            .collect();
        let any = wanted.contains(&ClusterValue::Any);
        let none = wanted.contains(&ClusterValue::None);
        let orgs: Vec<Uuid> = orgs.iter().map(Id::value).collect();
        Ok(ObjectSubquery::new(move |qb| {
            qb.push(
                "SELECT tr.id FROM trees tr \
                 LEFT JOIN irrigation_tree_states st ON st.tree_id = tr.id \
                 WHERE tr.organization_id = ANY(",
            )
            .push_bind(orgs.clone())
            .push(") AND (FALSE");
            if !clusters.is_empty() {
                qb.push(" OR st.cluster_id = ANY(")
                    .push_bind(clusters.clone())
                    .push(")");
            }
            if any {
                qb.push(" OR st.cluster_id IS NOT NULL");
            }
            if none {
                qb.push(" OR st.cluster_id IS NULL");
            }
            qb.push(")");
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_status_takes_the_names_of_the_api_and_the_old_spelling() {
        assert_eq!(parse_status("bad").unwrap(), WateringStatus::Bad);
        assert_eq!(
            parse_status("just_watered").unwrap(),
            WateringStatus::JustWatered
        );
        assert_eq!(
            parse_status("just watered").unwrap(),
            WateringStatus::JustWatered
        );
        assert!(matches!(
            parse_status("dry"),
            Err(ServiceError::Validation(_))
        ));
    }

    #[test]
    fn a_cluster_is_an_id_any_or_none() {
        let id = Uuid::now_v7();
        assert_eq!(
            parse_cluster(&id.to_string()).unwrap(),
            ClusterValue::Of(id)
        );
        assert_eq!(parse_cluster("any").unwrap(), ClusterValue::Any);
        assert_eq!(parse_cluster("none").unwrap(), ClusterValue::None);
        assert!(matches!(
            parse_cluster("nowhere"),
            Err(ServiceError::Validation(_))
        ));
    }
}
