use std::collections::BTreeMap;

use async_trait::async_trait;
use domain::{
    Id, RepositoryError,
    authorization::{ResourceKey, Visibility},
    module::dashboard::{AttentionItem, DashboardFigure, DashboardProvider, ObjectTotal, Severity},
};
use irrigation_domain::watering_status::WateringStatus;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{resources, targets::cluster_target};

const CLUSTER_DRY: &str = "cluster_dry";

pub struct IrrigationDashboard {
    pool: PgPool,
}

impl IrrigationDashboard {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

struct DryClusterRow {
    id: Uuid,
    name: String,
    organization_id: Uuid,
    severity: Severity,
    bad_trees: i64,
    moderate_trees: i64,
    total_trees: i64,
}

/// A critical cluster counts its bad trees, a warning one bad and moderate
/// trees. The `attention` query ranks by the same expression.
fn attention_from_row(row: DryClusterRow) -> AttentionItem {
    let affected = match row.severity {
        Severity::Critical => row.bad_trees,
        Severity::Warning => row.bad_trees + row.moderate_trees,
    };
    let weight = if row.total_trees == 0 {
        0.0
    } else {
        affected as f64 / row.total_trees as f64
    };
    AttentionItem {
        target: cluster_target(Id::new(row.id)),
        label: row.name,
        organization_id: Id::new(row.organization_id),
        severity: row.severity,
        weight,
        reason_code: CLUSTER_DRY,
        reason_values: BTreeMap::from([("affected", affected), ("total", row.total_trees)]),
    }
}

fn severity_of(status: WateringStatus) -> Option<Severity> {
    match status {
        WateringStatus::Bad => Some(Severity::Critical),
        WateringStatus::Moderate => Some(Severity::Warning),
        _ => None,
    }
}

#[async_trait]
impl DashboardProvider for IrrigationDashboard {
    fn resource(&self) -> ResourceKey {
        resources::TREE_CLUSTER
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn figures(&self, visible: &Visibility) -> Result<Vec<DashboardFigure>, RepositoryError> {
        let visible_ids = visible.clone().into_raw_ids();
        let row = sqlx::query!(
            r#"SELECT
                COUNT(*) FILTER (WHERE watering_status = 'bad')      AS "bad!: i64",
                COUNT(*) FILTER (WHERE watering_status = 'moderate') AS "moderate!: i64"
            FROM tree_clusters
            WHERE archived = false
              AND ($1::uuid[] IS NULL OR organization_id = ANY($1))"#,
            visible_ids.as_deref(),
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(vec![
            DashboardFigure {
                kind: "cluster_bad",
                count: row.bad,
                severity: Some(Severity::Critical),
            },
            DashboardFigure {
                kind: "cluster_moderate",
                count: row.moderate,
                severity: Some(Severity::Warning),
            },
        ])
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn attention(
        &self,
        visible: &Visibility,
        limit: usize,
    ) -> Result<Vec<AttentionItem>, RepositoryError> {
        let visible_ids = visible.clone().into_raw_ids();
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let rows = sqlx::query!(
            r#"SELECT
                id AS "id!",
                name AS "name!",
                organization_id AS "organization_id!",
                watering_status AS "watering_status!: WateringStatus",
                bad_trees AS "bad_trees!: i64",
                moderate_trees AS "moderate_trees!: i64",
                total_trees AS "total_trees!: i64"
            FROM (
                SELECT tc.id, tc.name, tc.organization_id, tc.watering_status,
                       COUNT(t.id) FILTER (WHERE t.watering_status = 'bad')      AS bad_trees,
                       COUNT(t.id) FILTER (WHERE t.watering_status = 'moderate') AS moderate_trees,
                       COUNT(t.id)                                               AS total_trees
                FROM tree_clusters tc
                LEFT JOIN trees t ON t.tree_cluster_id = tc.id
                WHERE tc.archived = false
                  AND tc.watering_status IN ('bad', 'moderate')
                  AND ($1::uuid[] IS NULL OR tc.organization_id = ANY($1))
                GROUP BY tc.id
            ) dry
            ORDER BY
                (watering_status <> 'bad'),
                CASE WHEN total_trees = 0 THEN 0
                     ELSE (bad_trees + CASE WHEN watering_status = 'moderate'
                                            THEN moderate_trees ELSE 0 END)::float8
                          / total_trees
                END DESC,
                name COLLATE "C"
            LIMIT $2"#,
            visible_ids.as_deref(),
            limit,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .filter_map(|row| {
                Some(attention_from_row(DryClusterRow {
                    id: row.id,
                    name: row.name,
                    organization_id: row.organization_id,
                    severity: severity_of(row.watering_status)?,
                    bad_trees: row.bad_trees,
                    moderate_trees: row.moderate_trees,
                    total_trees: row.total_trees,
                }))
            })
            .collect())
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn totals(&self, visible: &Visibility) -> Result<Vec<ObjectTotal>, RepositoryError> {
        let visible_ids = visible.clone().into_raw_ids();
        let row = sqlx::query!(
            r#"SELECT
                (SELECT COUNT(*) FROM trees
                  WHERE $1::uuid[] IS NULL OR organization_id = ANY($1))  AS "trees!: i64",
                (SELECT COUNT(*) FROM tree_clusters
                  WHERE archived = false
                    AND ($1::uuid[] IS NULL OR organization_id = ANY($1))) AS "clusters!: i64""#,
            visible_ids.as_deref(),
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(vec![
            ObjectTotal {
                kind: "tree",
                count: row.trees,
            },
            ObjectTotal {
                kind: "cluster",
                count: row.clusters,
            },
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(severity: Severity, bad: i64, moderate: i64, total: i64) -> DryClusterRow {
        DryClusterRow {
            id: Uuid::now_v7(),
            name: "Am Hafen".into(),
            organization_id: Uuid::now_v7(),
            severity,
            bad_trees: bad,
            moderate_trees: moderate,
            total_trees: total,
        }
    }

    #[test]
    fn weight_is_share_of_dry_trees() {
        let critical = attention_from_row(row(Severity::Critical, 7, 1, 9));
        assert_eq!(critical.severity, Severity::Critical);
        assert!((critical.weight - 7.0 / 9.0).abs() < 1e-9);
        assert_eq!(critical.reason_values["affected"], 7);
        assert_eq!(critical.reason_values["total"], 9);
        assert_eq!(critical.reason_code, "cluster_dry");

        let warning = attention_from_row(row(Severity::Warning, 1, 3, 11));
        assert_eq!(warning.severity, Severity::Warning);
        assert!((warning.weight - 4.0 / 11.0).abs() < 1e-9);
        assert_eq!(warning.reason_values["affected"], 4);
        assert_eq!(warning.reason_values["total"], 11);
    }

    #[test]
    fn cluster_without_trees_has_no_weight() {
        let item = attention_from_row(row(Severity::Critical, 0, 0, 0));
        assert_eq!(item.weight, 0.0);
    }

    #[test]
    fn only_bad_and_moderate_clusters_are_dry() {
        assert_eq!(severity_of(WateringStatus::Bad), Some(Severity::Critical));
        assert_eq!(
            severity_of(WateringStatus::Moderate),
            Some(Severity::Warning)
        );
        assert_eq!(severity_of(WateringStatus::Good), None);
    }
}
