use serde_json::Value;
use testkit::{ROOT_ORG_ID, TestAppBuilder, switch_module};

use crate::bins::{bin_body, id_of};

/// Bins is an inventory of its own: a build without any task module migrates and serves it.
#[tokio::test]
async fn bins_migrate_and_serve_without_waste() {
    let app = TestAppBuilder::new(vec![Box::new(bins_server::BinsModule)])
        .spawn()
        .await;
    switch_module(&app, "bins", ROOT_ORG_ID, Some(true)).await;

    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name::text FROM information_schema.columns
         WHERE table_name = 'bins' ORDER BY column_name",
    )
    .fetch_all(&app.db_pool)
    .await
    .unwrap();
    assert!(columns.contains(&"depth_cm".to_owned()), "{columns:?}");
    assert!(
        !columns
            .iter()
            .any(|c| c.starts_with("fill_") || c == "last_emptied_at"),
        "{columns:?}"
    );
    let waste_tables: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.tables WHERE table_name LIKE 'waste%'",
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(waste_tables, 0);

    let res = app.post_json("/api/v1/bins", &bin_body("AB-1")).await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());
    let bin = id_of(&res.json::<Value>().await.unwrap());
    let res = app.post_json("/api/v1/bins", &bin_body("AB-1")).await;
    assert_eq!(res.status(), 409);
    assert_eq!(
        app.delete(&format!("/api/v1/bins/{bin}")).await.status(),
        204
    );
}
