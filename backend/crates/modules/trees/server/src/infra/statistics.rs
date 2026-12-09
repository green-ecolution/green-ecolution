use domain::{
    RepositoryError,
    module::{ModuleCount, ModuleStatistics},
};
use sqlx::PgPool;

pub struct TreeStatistics {
    pool: PgPool,
}

impl TreeStatistics {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl ModuleStatistics for TreeStatistics {
    #[tracing::instrument(level = "debug", skip(self))]
    async fn counts(&self) -> Result<Vec<ModuleCount>, RepositoryError> {
        let trees = sqlx::query_scalar!(r#"SELECT COUNT(*) AS "count!" FROM trees"#)
            .fetch_one(&self.pool)
            .await?;
        Ok(vec![ModuleCount {
            kind: "tree",
            count: trees,
        }])
    }
}
