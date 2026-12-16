use domain::user::UserProfileReader;
use server::infra::pg_user_profile::PgUserProfileRepository;
use sqlx::PgPool;
use testkit::{ROOT_ORG_ID, spawn_on_history};
use uuid::Uuid;

use crate::helpers::BEFORE_PLAN_SELECTABLE_RENAME;

#[tokio::test]
async fn renaming_the_column_keeps_a_profile_that_is_not_selectable() {
    let id = Uuid::now_v7();
    let app = spawn_on_history(
        app::modules::registered(),
        &app::history::ARCHIVE,
        BEFORE_PLAN_SELECTABLE_RENAME,
        async |pool: &PgPool| {
            sqlx::query(
                "INSERT INTO user_profiles (id, organization_id, watering_plan_selectable)
                 VALUES ($1, $2, FALSE)",
            )
            .bind(id)
            .bind(ROOT_ORG_ID)
            .execute(pool)
            .await
            .unwrap();
        },
    )
    .await;

    let loaded = PgUserProfileRepository::new(app.db_pool.clone())
        .by_ids(&[id])
        .await
        .unwrap();

    assert!(!loaded[0].plan_selectable);
}
