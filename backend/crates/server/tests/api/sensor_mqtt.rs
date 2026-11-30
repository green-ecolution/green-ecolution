use crate::helpers::{
    create_prepared_sensor, ingest_level, insert_thing, probe_model_id, sensor_body, sensor_model,
    spawn_active, spawn_app, thing_target,
};
use domain::sensor::{SensorId, repository::NormalizedValue};
use rust_decimal::Decimal;
use serde_json::json;
use server::service::sensor_service::ReadingIngest;
use testkit::{ROOT_ORG_ID, TestApp};
use uuid::Uuid;

async fn create_sensor(app: &TestApp, id: &str, model_id: Uuid) {
    let r = app
        .post_json("/api/v1/sensors", &sensor_body(id, model_id))
        .await;
    assert_eq!(r.status().as_u16(), 201, "sensor create failed");
}

async fn ability_value_count(app: &TestApp, sensor_id: &str) -> i64 {
    sqlx::query_scalar!(
        r#"SELECT COUNT(*) AS "count!"
           FROM sensor_data_ability_values dav
           JOIN sensor_data sd ON sd.id = dav.sensor_data_id
           WHERE sd.sensor_id = $1"#,
        sensor_id
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap()
}

async fn probe_ability(app: &TestApp, depth_cm: i32) -> Uuid {
    sensor_model(app, probe_model_id(app).await)
        .await
        .ability_id_for("test_level", depth_cm)
        .expect("the probe measures at this depth")
}

#[tokio::test]
async fn ingest_writes_normalized_values_and_derives_online() {
    let app = spawn_active().await;
    create_prepared_sensor(&app, "eui-mqtt-level").await;
    let thing = insert_thing(&app, ROOT_ORG_ID, "Behälter").await;
    let r = app
        .post_json(
            "/api/v1/sensors/eui-mqtt-level/activate",
            &thing_target(thing),
        )
        .await;
    assert_eq!(r.status().as_u16(), 200);

    ingest_level(&app, "eui-mqtt-level", 45.0)
        .await
        .expect("ingest succeeds");

    let count = ability_value_count(&app, "eui-mqtt-level").await;
    assert_eq!(count, 1, "expected 1 normalized value, got {count}");

    let view = app.get("/api/v1/sensors/eui-mqtt-level").await;
    let body: serde_json::Value = view.json().await.unwrap();
    assert_eq!(body["status"], "online");
}

#[tokio::test]
async fn ingest_writes_prebuilt_normalized_values() {
    let app = spawn_app().await;
    let model_id = probe_model_id(&app).await;
    create_sensor(&app, "eui-mqtt-probe", model_id).await;
    let ab_40 = probe_ability(&app, 40).await;
    let ab_80 = probe_ability(&app, 80).await;

    let normalized = vec![
        NormalizedValue {
            model_ability_id: ab_40,
            value: Decimal::from_f64_retain(42.0).unwrap(),
            issue: None,
        },
        NormalizedValue {
            model_ability_id: ab_80,
            value: Decimal::from_f64_retain(25.0).unwrap(),
            issue: None,
        },
    ];
    let raw_payload = json!({
        "device": "eui-mqtt-probe",
        "readings": [
            {"ability": "test_level", "depth": 40, "value": 42.0},
            {"ability": "test_level", "depth": 80, "value": 25.0},
        ]
    });

    app.state
        .sensor_service
        .ingest_reading(ReadingIngest {
            sensor_id: SensorId::new("eui-mqtt-probe").unwrap(),
            raw_payload,
            normalized,
        })
        .await
        .unwrap();

    let count = ability_value_count(&app, "eui-mqtt-probe").await;
    assert_eq!(count, 2);
}

#[tokio::test]
async fn prepared_sensor_ingest_persists_reading_without_a_target() {
    let app = spawn_app().await;
    let model_id = probe_model_id(&app).await;
    create_sensor(&app, "eui-mqtt-prep", model_id).await;

    let ab_40 = probe_ability(&app, 40).await;
    let normalized = vec![NormalizedValue {
        model_ability_id: ab_40,
        value: Decimal::from_f64_retain(33.0).unwrap(),
        issue: None,
    }];

    app.state
        .sensor_service
        .ingest_reading(ReadingIngest {
            sensor_id: SensorId::new("eui-mqtt-prep").unwrap(),
            raw_payload: json!({"device": "eui-mqtt-prep"}),
            normalized,
        })
        .await
        .unwrap();

    let reading_count: i64 = sqlx::query_scalar!(
        r#"SELECT COUNT(*) AS "count!" FROM sensor_data WHERE sensor_id = $1"#,
        "eui-mqtt-prep"
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(reading_count, 1);

    // Never activated → derived status stays prepared regardless of readings.
    let view = app.get("/api/v1/sensors/eui-mqtt-prep").await;
    let body: serde_json::Value = view.json().await.unwrap();
    assert_eq!(body["status"], "prepared");
}

#[tokio::test]
async fn writer_persists_the_plausibility_verdict() {
    let app = spawn_app().await;
    let model_id = probe_model_id(&app).await;
    create_sensor(&app, "eui-verdict", model_id).await;
    let ability_id = probe_ability(&app, 40).await;

    app.state
        .sensor_service
        .ingest_reading(ReadingIngest {
            sensor_id: SensorId::new("eui-verdict").unwrap(),
            raw_payload: json!({ "device": "eui-verdict" }),
            normalized: vec![NormalizedValue {
                model_ability_id: ability_id,
                value: Decimal::new(65535, 1),
                issue: Some(
                    domain::sensor::plausibility::PlausibilityIssue::OutOfRange {
                        min: 0.0,
                        max: 100.0,
                    },
                ),
            }],
        })
        .await
        .expect("ingest succeeds");

    let row = sqlx::query!(
        r#"SELECT dav.plausible AS "plausible!", dav.quality_reason
           FROM sensor_data_ability_values dav
           JOIN sensor_data sd ON sd.id = dav.sensor_data_id
           WHERE sd.sensor_id = 'eui-verdict'"#
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert!(!row.plausible);
    assert_eq!(row.quality_reason.as_deref(), Some("out_of_range"));
}

#[tokio::test]
async fn last_plausible_values_skips_flagged_readings() {
    use domain::sensor::SensorReadingReader;
    use server::infra::pg_sensor::PgSensorRepository;

    let app = spawn_app().await;
    let model_id = probe_model_id(&app).await;
    create_sensor(&app, "eui-lastplaus", model_id).await;
    let ability_id = probe_ability(&app, 40).await;

    let ingest = |value: Decimal, issue| ReadingIngest {
        sensor_id: SensorId::new("eui-lastplaus").unwrap(),
        raw_payload: json!({ "device": "eui-lastplaus" }),
        normalized: vec![NormalizedValue {
            model_ability_id: ability_id,
            value,
            issue,
        }],
    };

    app.state
        .sensor_service
        .ingest_reading(ingest(Decimal::new(420, 1), None))
        .await
        .expect("plausible ingest succeeds");
    app.state
        .sensor_service
        .ingest_reading(ingest(
            Decimal::new(65535, 1),
            Some(
                domain::sensor::plausibility::PlausibilityIssue::OutOfRange {
                    min: 0.0,
                    max: 100.0,
                },
            ),
        ))
        .await
        .expect("flagged ingest succeeds");

    let repo = PgSensorRepository::new(
        app.db_pool.clone(),
        chrono::Duration::hours(24),
        3,
        &domain::sensor_model::AbilityCatalog::core(),
    );
    let latest = repo
        .last_plausible_values(&SensorId::new("eui-lastplaus").unwrap())
        .await
        .expect("query succeeds");

    assert_eq!(latest.len(), 1);
    assert_eq!(latest[0].model_ability_id, ability_id);
    assert_eq!(latest[0].value, Decimal::new(420, 1));
}

#[tokio::test]
async fn ingest_flags_a_value_outside_the_declared_range() {
    let app = spawn_active().await;
    let model_id = probe_model_id(&app).await;
    create_sensor(&app, "eui-sentinel", model_id).await;
    let thing = insert_thing(&app, ROOT_ORG_ID, "Behälter").await;
    let r = app
        .post_json(
            "/api/v1/sensors/eui-sentinel/activate",
            &thing_target(thing),
        )
        .await;
    assert_eq!(r.status().as_u16(), 200);
    let ability_40 = probe_ability(&app, 40).await;

    app.state
        .sensor_service
        .ingest_reading(ReadingIngest {
            sensor_id: SensorId::new("eui-sentinel").unwrap(),
            raw_payload: json!({ "device": "eui-sentinel" }),
            normalized: vec![NormalizedValue {
                model_ability_id: ability_40,
                value: Decimal::new(65535, 1),
                issue: None,
            }],
        })
        .await
        .expect("ingest succeeds");

    let row = sqlx::query!(
        r#"SELECT dav.plausible AS "plausible!", dav.quality_reason
           FROM sensor_data_ability_values dav
           JOIN sensor_data sd ON sd.id = dav.sensor_data_id
           WHERE sd.sensor_id = 'eui-sentinel'"#
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert!(!row.plausible, "the service must flag the sentinel itself");
    assert_eq!(row.quality_reason.as_deref(), Some("out_of_range"));
}

#[tokio::test]
async fn ingest_keeps_the_plausible_depth_of_a_partly_faulty_uplink() {
    let app = spawn_app().await;
    let model_id = probe_model_id(&app).await;
    create_sensor(&app, "eui-partial", model_id).await;
    let ability_40 = probe_ability(&app, 40).await;
    let ability_80 = probe_ability(&app, 80).await;

    app.state
        .sensor_service
        .ingest_reading(ReadingIngest {
            sensor_id: SensorId::new("eui-partial").unwrap(),
            raw_payload: json!({ "device": "eui-partial" }),
            normalized: vec![
                NormalizedValue {
                    model_ability_id: ability_40,
                    value: Decimal::new(65535, 1),
                    issue: None,
                },
                NormalizedValue {
                    model_ability_id: ability_80,
                    value: Decimal::new(380, 1),
                    issue: None,
                },
            ],
        })
        .await
        .expect("ingest succeeds");

    let flagged = sqlx::query_scalar!(
        r#"SELECT COUNT(*) AS "count!"
           FROM sensor_data_ability_values dav
           JOIN sensor_data sd ON sd.id = dav.sensor_data_id
           WHERE sd.sensor_id = 'eui-partial' AND NOT dav.plausible"#
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(flagged, 1, "only the 40 cm probe is faulty");
}
