use async_trait::async_trait;
use domain::{
    RepositoryError,
    authorization::{ResourceKey, Visibility},
    module::dashboard::{AttentionItem, DashboardFigure, DashboardProvider, ObjectTotal},
};
use sqlx::PgPool;

use crate::resources;

/// The setup step's total; what needs attention about a bin is a task's.
pub struct BinsDashboard {
    pool: PgPool,
}

impl BinsDashboard {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl DashboardProvider for BinsDashboard {
    fn resource(&self) -> ResourceKey {
        resources::WASTE_BIN
    }

    async fn figures(
        &self,
        _visible: &Visibility,
    ) -> Result<Vec<DashboardFigure>, RepositoryError> {
        Ok(Vec::new())
    }

    async fn attention(
        &self,
        _visible: &Visibility,
        _limit: usize,
    ) -> Result<Vec<AttentionItem>, RepositoryError> {
        Ok(Vec::new())
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn totals(&self, visible: &Visibility) -> Result<Vec<ObjectTotal>, RepositoryError> {
        let visible_ids = visible.clone().into_raw_ids();
        let count = sqlx::query_scalar!(
            r#"SELECT COUNT(*) AS "count!" FROM bins
            WHERE $1::uuid[] IS NULL OR organization_id = ANY($1)"#,
            visible_ids.as_deref(),
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(vec![ObjectTotal { kind: "bin", count }])
    }
}
