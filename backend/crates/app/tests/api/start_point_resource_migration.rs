use uuid::Uuid;

use testkit::ROOT_ORG_ID;

#[tokio::test]
async fn holders_of_watering_plan_rights_receive_the_matching_start_point_rights() {
    let app = testkit::spawn_on_history(
        app::modules::registered(),
        &app::history::ARCHIVE,
        crate::helpers::BEFORE_START_POINT_RESOURCE,
        async |pool: &sqlx::PgPool| {
            sqlx::query("INSERT INTO roles (id, organization_id, name, permissions) VALUES ($1, $2, 'planner', $3)")
                .bind(Uuid::now_v7())
                .bind(ROOT_ORG_ID)
                .bind(vec!["watering_plan:read".to_string(), "watering_plan:update".to_string()])
                .execute(pool)
                .await
                .unwrap();
            sqlx::query("INSERT INTO plugins (id, slug, name, organization_id, permissions, required_permissions) VALUES ($1, 'p', 'P', $2, $3, $4)")
                .bind(Uuid::now_v7())
                .bind(ROOT_ORG_ID)
                .bind(vec!["watering_plan:read".to_string()])
                .bind(vec!["watering_plan:update".to_string()])
                .execute(pool)
                .await
                .unwrap();
        },
    )
    .await;

    let mut role: Vec<String> =
        sqlx::query_scalar("SELECT permissions FROM roles WHERE name = 'planner'")
            .fetch_one(&app.db_pool)
            .await
            .unwrap();
    role.sort();
    assert_eq!(
        role,
        [
            "start_point:read",
            "start_point:update",
            "watering_plan:read",
            "watering_plan:update"
        ]
    );

    let (granted, required): (Vec<String>, Vec<String>) =
        sqlx::query_as("SELECT permissions, required_permissions FROM plugins WHERE slug = 'p'")
            .fetch_one(&app.db_pool)
            .await
            .unwrap();
    assert_eq!(granted, ["watering_plan:read", "start_point:read"]);
    assert_eq!(required, ["watering_plan:update"]);

    let templates_with_plan: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM roles WHERE organization_id IS NULL
         AND permissions::text LIKE '%watering_plan:read%'",
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert!(
        templates_with_plan > 0,
        "no template holds watering_plan:read"
    );

    let templates_missing_start_point: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM roles WHERE organization_id IS NULL
         AND permissions::text LIKE '%watering_plan:read%'
         AND NOT permissions @> ARRAY['start_point:read']",
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(templates_missing_start_point, 0);
}
