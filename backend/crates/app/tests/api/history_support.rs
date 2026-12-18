//! Databases of the old migration history, shared by the tests of the switch
//! and of the `migrate` binary.

use sqlx::{Executor, PgPool, migrate::Migrator};

use app::history::{ARCHIVE, LAST_BASE};
use server::migrations::history_until;

/// The last migration of release v0.9.0; 18 old ones came after it.
pub const V0_9_0: i64 = 20261029100000;

pub async fn all_migrations() -> Migrator {
    server::migrations::migrator(&app::modules::registered())
        .await
        .unwrap()
}

pub async fn bases() -> Migrator {
    history_until(&all_migrations().await, LAST_BASE)
}

pub async fn database_after(history: &Migrator) -> PgPool {
    let pool = testkit::empty_database().await;
    history.run(&pool).await.unwrap();
    pool
}

pub async fn legacy_database(cutoff: i64) -> PgPool {
    let pool = database_after(&history_until(&ARCHIVE, cutoff)).await;
    insert_readings(&pool).await;
    pool.execute(
        "INSERT INTO sensor_quality_acknowledgements (sensor_id, acknowledged_at, acknowledged_by)
           VALUES ('probe', now(), gen_random_uuid())",
    )
    .await
    .unwrap();
    pool
}

pub async fn insert_readings(pool: &PgPool) {
    pool.execute(
        "INSERT INTO sensors (id, model_id, type, organization_id)
           SELECT 'probe', m.id, 'lorawan', o.id
             FROM sensor_models m, organizations o
            WHERE m.name = 'EcoDrizzler' AND o.parent_id IS NULL;
         INSERT INTO sensor_data (id, sensor_id, data)
           SELECT gen_random_uuid(), 'probe', jsonb_build_object('n', n) FROM generate_series(1, 3) n;
         INSERT INTO sensor_data_ability_values (sensor_data_id, sensor_model_ability_id, value)
           SELECT d.id, a.id, 1
             FROM sensor_data d, (SELECT id FROM sensor_model_abilities LIMIT 2) a;",
    )
    .await
    .unwrap();
}

/// Every row of the bookkeeping, timestamps included.
pub async fn bookkeeping(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar("SELECT m::text FROM _sqlx_migrations m ORDER BY version")
        .fetch_all(pool)
        .await
        .unwrap()
}
