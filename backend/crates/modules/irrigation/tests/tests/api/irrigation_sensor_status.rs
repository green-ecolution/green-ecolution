use crate::helpers::{IrrigationFixtures, spawn_app};
use testkit::TestApp;
use uuid::Uuid;

async fn insert_sensor(app: &TestApp, id: &str, activated: bool) {
    let model_id = app.ecodrizzler_model_id().await;
    let activated_at = activated.then(|| chrono::Utc::now().naive_utc());
    sqlx::query!(
        r#"INSERT INTO sensors (id, activated_at, type, model_id, organization_id)
        VALUES ($1, $2, 'lorawan', $3, '01980000-0000-7000-8000-000000000001')"#,
        id,
        activated_at,
        model_id,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    sqlx::query!(
        r#"INSERT INTO sensor_lorawan (id, serial_number, dev_eui, app_eui, app_key)
        VALUES ($1, '', '', '', '')"#,
        id,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
}

async fn soil_tension_ability_id(app: &TestApp, depth_cm: i32) -> Uuid {
    sqlx::query_scalar!(
        r#"SELECT sma.id
           FROM sensor_model_abilities sma
           JOIN sensor_models m ON m.id = sma.sensor_model_id AND m.name = 'EcoDrizzler'
           JOIN sensor_abilities sa ON sa.id = sma.sensor_ability_id
           WHERE sa.ability = 'soil_tension' AND sma.depth_cm = $1"#,
        depth_cm,
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap()
}

/// One uplink carrying a single soil-tension value with an explicit verdict.
async fn insert_uplink(app: &TestApp, sensor_id: &str, value: f64, plausible: bool) {
    let data_id = Uuid::now_v7();
    let ability_id = soil_tension_ability_id(app, 30).await;
    sqlx::query!(
        r#"INSERT INTO sensor_data (id, sensor_id, data) VALUES ($1, $2, '{}'::jsonb)"#,
        data_id,
        sensor_id,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    sqlx::query!(
        r#"INSERT INTO sensor_data_ability_values
             (sensor_data_id, sensor_model_ability_id, value, plausible, quality_reason)
           VALUES ($1, $2, $3::float8::numeric, $4, CASE WHEN $4 THEN NULL ELSE 'out_of_range' END)"#,
        data_id,
        ability_id,
        value,
        plausible,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn three_faulty_soil_tension_uplinks_mark_the_sensor_as_suspect() {
    let app = spawn_app().await;
    insert_sensor(&app, "eui-suspect", true).await;

    let body: serde_json::Value = app
        .get("/api/v1/sensors/eui-suspect")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(body["data_health"], "ok");
    assert_eq!(body["implausible_recent"], 0);

    for _ in 0..3 {
        insert_uplink(&app, "eui-suspect", 6553.5, false).await;
    }

    let body: serde_json::Value = app
        .get("/api/v1/sensors/eui-suspect")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(body["data_health"], "suspect");
    assert_eq!(body["implausible_recent"], 3);
}
