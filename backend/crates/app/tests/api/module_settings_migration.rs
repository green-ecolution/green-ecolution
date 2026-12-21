use serde_json::{Value, json};
use sqlx::PgPool;

use crate::helpers::{BEFORE_MODULE_SETTINGS, get_json};
use testkit::spawn_on_history;

const ROOT: &str = "01980000-0000-7000-8000-000000000001";
const A: &str = "01980000-0000-7000-8000-0000000000a0";
const A1: &str = "01980000-0000-7000-8000-0000000000a1";
const A1A: &str = "01980000-0000-7000-8000-0000000000a2";
const B: &str = "01980000-0000-7000-8000-0000000000b0";

/// (organization, module, key, value, inherited value), worked out with the
/// inheritance rule of the former tables and the instance defaults 80 l,
/// 86400 s and 80 %.
fn expected() -> Vec<(&'static str, &'static str, &'static str, Value, Value)> {
    vec![
        (ROOT, "irrigation", "water_demand", json!(55.0), json!(80.0)),
        (A, "irrigation", "water_demand", json!(55.0), json!(55.0)),
        (A1, "irrigation", "water_demand", json!(55.0), json!(55.0)),
        (A1A, "irrigation", "water_demand", json!(70.0), json!(55.0)),
        (B, "irrigation", "water_demand", json!(55.0), json!(55.0)),
        (
            ROOT,
            "irrigation",
            "just_watered_ttl_secs",
            json!(86_400),
            json!(86_400),
        ),
        (
            A,
            "irrigation",
            "just_watered_ttl_secs",
            json!(86_400),
            json!(86_400),
        ),
        (
            A1,
            "irrigation",
            "just_watered_ttl_secs",
            json!(7_200),
            json!(86_400),
        ),
        (
            A1A,
            "irrigation",
            "just_watered_ttl_secs",
            json!(7_200),
            json!(7_200),
        ),
        (
            B,
            "irrigation",
            "just_watered_ttl_secs",
            json!(86_400),
            json!(86_400),
        ),
        (ROOT, "waste", "full_threshold", json!(80), json!(80)),
        (A, "waste", "full_threshold", json!(60), json!(80)),
        (A1, "waste", "full_threshold", json!(60), json!(60)),
        (A1A, "waste", "full_threshold", json!(90), json!(60)),
        (B, "waste", "full_threshold", json!(80), json!(80)),
    ]
}

async fn seed_old_schema(pool: &PgPool) {
    sqlx::raw_sql(include_str!("module_settings_migration_seed.sql"))
        .execute(pool)
        .await
        .expect("seed old schema");
}

#[tokio::test]
async fn every_organization_keeps_its_effective_settings() {
    let app = spawn_on_history(
        app::modules::registered(),
        &app::history::ARCHIVE,
        BEFORE_MODULE_SETTINGS,
        async |pool: &PgPool| seed_old_schema(pool).await,
    )
    .await;

    for (org, module, key, value, inherited) in expected() {
        let body = get_json(
            &app,
            &format!("/api/v1/organizations/{org}/settings/{module}"),
        )
        .await;
        assert_eq!(body[key]["value"], value, "{module}.{key} at {org}");
        assert_eq!(
            body[key]["inherited_value"], inherited,
            "{module}.{key} at {org}"
        );
    }

    let old_tables: (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT to_regclass('irrigation_settings')::text, to_regclass('waste_settings')::text",
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(old_tables, (None, None));

    let rows_of_b: i64 =
        sqlx::query_scalar("SELECT count(*) FROM module_settings WHERE organization_id = $1::uuid")
            .bind(B)
            .fetch_one(&app.db_pool)
            .await
            .unwrap();
    assert_eq!(rows_of_b, 0, "a row of nulls carries no value");

    let history: Vec<(Option<String>, String)> = sqlx::query_as(
        "SELECT module_key, setting_key FROM organization_settings_history ORDER BY id",
    )
    .fetch_all(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(
        history,
        vec![
            (Some("irrigation".into()), "water_demand".into()),
            (Some("irrigation".into()), "just_watered_ttl_secs".into()),
            (Some("waste".into()), "full_threshold".into()),
            (None, "sensor_offline_after".into()),
        ]
    );
}
