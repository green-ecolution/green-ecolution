use std::collections::HashMap;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};

use domain::{Id, IdSliceExt, RawId, RepositoryError, authorization::Visibility, sensor::SensorId};
use irrigation_domain::{
    cluster::TreeCluster,
    tree_state::{TreeState, TreeStateReader, TreeStateSnapshot, TreeStateWriter},
    watering_status::WateringStatus,
};
use trees_domain::tree::Tree;

pub struct PgTreeStateRepository {
    pool: PgPool,
}

impl PgTreeStateRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// The sensors on the trees of `ids`; a tree without one is left out.
#[async_trait]
pub trait TreeSensors: Send + Sync {
    async fn sensor_ids(
        &self,
        ids: &[Id<Tree>],
    ) -> Result<HashMap<Id<Tree>, SensorId>, RepositoryError>;

    /// The cluster of the tree the sensor hangs on.
    async fn cluster_of_sensor(
        &self,
        sensor: &SensorId,
    ) -> Result<Option<Id<TreeCluster>>, RepositoryError>;
}

#[async_trait]
impl TreeSensors for PgTreeStateRepository {
    async fn sensor_ids(
        &self,
        ids: &[Id<Tree>],
    ) -> Result<HashMap<Id<Tree>, SensorId>, RepositoryError> {
        let ids: Vec<RawId> = ids.to_values();
        let rows = sqlx::query!(
            r#"SELECT target_id, sensor_id FROM sensor_attachments
            WHERE module_key = 'trees' AND target_kind = 'tree'
              AND target_id = ANY($1::uuid[])"#,
            &ids
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|r| Ok((Id::new(r.target_id), SensorId::new(r.sensor_id)?)))
            .collect()
    }

    async fn cluster_of_sensor(
        &self,
        sensor: &SensorId,
    ) -> Result<Option<Id<TreeCluster>>, RepositoryError> {
        let cluster = sqlx::query_scalar!(
            r#"SELECT s.cluster_id FROM sensor_attachments sa
            JOIN irrigation_tree_states s ON s.tree_id = sa.target_id
            WHERE sa.module_key = 'trees' AND sa.target_kind = 'tree'
              AND sa.sensor_id = $1"#,
            sensor.as_str()
        )
        .fetch_optional(&self.pool)
        .await?
        .flatten();
        Ok(cluster.map(Id::new))
    }
}

struct StateRow {
    tree_id: RawId,
    cluster_id: Option<RawId>,
    watering_status: WateringStatus,
    last_watered: Option<DateTime<Utc>>,
}

impl From<StateRow> for TreeState {
    fn from(row: StateRow) -> Self {
        TreeState::reconstitute(TreeStateSnapshot {
            tree_id: row.tree_id,
            cluster_id: row.cluster_id,
            watering_status: row.watering_status,
            last_watered: row.last_watered,
        })
    }
}

#[async_trait]
impl TreeStateReader for PgTreeStateRepository {
    async fn by_ids(&self, ids: &[Id<Tree>]) -> Result<Vec<TreeState>, RepositoryError> {
        let ids: Vec<RawId> = ids.to_values();
        let rows = sqlx::query_as!(
            StateRow,
            r#"SELECT tree_id, cluster_id,
                      watering_status AS "watering_status: WateringStatus",
                      last_watered AS "last_watered: DateTime<Utc>"
            FROM irrigation_tree_states WHERE tree_id = ANY($1::uuid[])"#,
            &ids
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(TreeState::from).collect())
    }

    async fn by_cluster(
        &self,
        cluster: Id<TreeCluster>,
    ) -> Result<Vec<TreeState>, RepositoryError> {
        let rows = sqlx::query_as!(
            StateRow,
            r#"SELECT tree_id, cluster_id,
                      watering_status AS "watering_status: WateringStatus",
                      last_watered AS "last_watered: DateTime<Utc>"
            FROM irrigation_tree_states WHERE cluster_id = $1"#,
            cluster.value()
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(TreeState::from).collect())
    }
}

#[async_trait]
impl TreeStateWriter for PgTreeStateRepository {
    async fn save_status(&self, state: &TreeState) -> Result<(), RepositoryError> {
        // A new row starts without cluster: had the tree joined one, the row would exist.
        sqlx::query!(
            r#"INSERT INTO irrigation_tree_states (tree_id, watering_status, last_watered)
            VALUES ($1, $2, $3)
            ON CONFLICT (tree_id) DO UPDATE SET
                watering_status = EXCLUDED.watering_status,
                last_watered = EXCLUDED.last_watered"#,
            state.tree_id.value(),
            state.watering_status() as WateringStatus,
            state.last_watered().map(|t| t.naive_utc()),
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn leave_cluster(
        &self,
        tree: Id<Tree>,
        cluster: Id<TreeCluster>,
    ) -> Result<bool, RepositoryError> {
        let result = sqlx::query!(
            r#"UPDATE irrigation_tree_states SET cluster_id = NULL
            WHERE tree_id = $1 AND cluster_id = $2"#,
            tree.value(),
            cluster.value(),
        )
        .execute(&self.pool)
        .await?;
        Ok(result.rows_affected() > 0)
    }
}

/// Which trees a state request asks about.
pub enum StateScope {
    Ids(Vec<RawId>),
    Bbox(domain::shared::geo::BoundingBox),
}

/// A tree's state as the tree views show it beside the tree.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TreeStateView {
    pub tree_id: RawId,
    pub watering_status: WateringStatus,
    pub last_watered: Option<DateTime<Utc>>,
    pub cluster_id: Option<RawId>,
    pub cluster_name: Option<String>,
}

impl PgTreeStateRepository {
    /// One statement for every tree asked about; a tree without a state row
    /// comes back `unknown`, without cluster.
    pub async fn states_in(
        &self,
        orgs: Vec<RawId>,
        scope: StateScope,
    ) -> Result<Vec<TreeStateView>, RepositoryError> {
        let mut qb = sqlx::QueryBuilder::new(
            "SELECT t.id AS tree_id, \
                    COALESCE(s.watering_status, 'unknown') AS watering_status, \
                    s.last_watered AT TIME ZONE 'UTC' AS last_watered, \
                    s.cluster_id, c.name AS cluster_name \
             FROM trees t \
             LEFT JOIN irrigation_tree_states s ON s.tree_id = t.id \
             LEFT JOIN tree_clusters c ON c.id = s.cluster_id \
             WHERE t.organization_id = ANY(",
        );
        qb.push_bind(orgs).push(")");
        match scope {
            StateScope::Ids(ids) => {
                qb.push(" AND t.id = ANY(").push_bind(ids).push(")");
            }
            StateScope::Bbox(bbox) => {
                qb.push(" AND ST_Intersects(t.geometry, ST_MakeEnvelope(")
                    .push_bind(bbox.sw_lng())
                    .push(", ")
                    .push_bind(bbox.sw_lat())
                    .push(", ")
                    .push_bind(bbox.ne_lng())
                    .push(", ")
                    .push_bind(bbox.ne_lat())
                    .push(", 4326))");
            }
        }
        Ok(qb.build_query_as().fetch_all(&self.pool).await?)
    }
}

/// Runs in the transaction that saves the cluster.
pub(crate) async fn set_members(
    conn: &mut PgConnection,
    cluster: Id<TreeCluster>,
    ids: &[Id<Tree>],
) -> Result<(), RepositoryError> {
    let ids: Vec<RawId> = ids.to_values();
    sqlx::query!(
        r#"UPDATE irrigation_tree_states SET cluster_id = NULL
        WHERE cluster_id = $1 AND NOT (tree_id = ANY($2::uuid[]))"#,
        cluster.value(),
        &ids
    )
    .execute(&mut *conn)
    .await?;
    // Unknown ids are skipped, as the old update on `trees` did.
    sqlx::query!(
        r#"INSERT INTO irrigation_tree_states (tree_id, cluster_id)
        SELECT t.id, $1 FROM trees t WHERE t.id = ANY($2::uuid[])
        ON CONFLICT (tree_id) DO UPDATE SET cluster_id = EXCLUDED.cluster_id"#,
        cluster.value(),
        &ids
    )
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// A cluster member as the cluster detail shows it: master data with its state.
#[derive(Debug, Clone)]
pub struct ClusterTreeView {
    pub id: RawId,
    pub updated_at: DateTime<Utc>,
    pub cluster_id: Option<RawId>,
    pub sensor_id: Option<String>,
    pub planting_year: i32,
    pub species: String,
    pub number: String,
    pub latitude: f64,
    pub longitude: f64,
    pub watering_status: WateringStatus,
    pub description: Option<String>,
    pub last_watered: Option<DateTime<Utc>>,
    pub provider: Option<String>,
    pub additional_info: Option<serde_json::Value>,
    pub organization_id: RawId,
}

#[async_trait]
pub trait ClusterTrees: Send + Sync {
    /// Ordered by tree number.
    async fn views(&self, ids: &[Id<Tree>]) -> Result<Vec<ClusterTreeView>, RepositoryError>;
    /// All visible trees of the inventory, clustered or not.
    async fn count(&self, visible: Visibility) -> Result<i64, RepositoryError>;
}

#[async_trait]
impl ClusterTrees for PgTreeStateRepository {
    async fn views(&self, ids: &[Id<Tree>]) -> Result<Vec<ClusterTreeView>, RepositoryError> {
        let ids: Vec<RawId> = ids.to_values();
        Ok(sqlx::query_as!(
            ClusterTreeView,
            r#"SELECT t.id,
                      t.updated_at AS "updated_at: DateTime<Utc>",
                      s.cluster_id AS "cluster_id?",
                      sa.sensor_id AS "sensor_id?",
                      t.planting_year, t.species, t.number, t.latitude, t.longitude,
                      COALESCE(s.watering_status, 'unknown') AS "watering_status!: WateringStatus",
                      t.description,
                      s.last_watered AS "last_watered?: DateTime<Utc>",
                      t.provider,
                      t.additional_informations AS additional_info,
                      t.organization_id
            FROM trees t
            LEFT JOIN irrigation_tree_states s ON s.tree_id = t.id
            LEFT JOIN sensor_attachments sa
                   ON sa.module_key = 'trees' AND sa.target_kind = 'tree' AND sa.target_id = t.id
            WHERE t.id = ANY($1::uuid[])
            ORDER BY t.number, t.id"#,
            &ids
        )
        .fetch_all(&self.pool)
        .await?)
    }

    async fn count(&self, visible: Visibility) -> Result<i64, RepositoryError> {
        let visible_ids = visible.into_raw_ids();
        Ok(sqlx::query_scalar!(
            r#"SELECT COUNT(*) AS "count!" FROM trees
            WHERE $1::uuid[] IS NULL OR organization_id = ANY($1)"#,
            visible_ids.as_deref(),
        )
        .fetch_one(&self.pool)
        .await?)
    }
}
