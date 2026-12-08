use serde_json::{Value, json};
use uuid::Uuid;

use crate::helpers::{KEY, create_bin, id_of, insert_bin, set_fill, waste_app};
use testkit::{ROOT_ORG_ID, TestApp, child_org, set_module};

async fn states_by_ids(app: &TestApp, ids: &[Uuid]) -> Value {
    let res = app
        .post_json("/api/v1/waste/bins/states", &json!({ "ids": ids }))
        .await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
    res.json().await.unwrap()
}

#[tokio::test]
async fn states_by_ids_answer_unknown_for_a_bin_without_row() {
    let app = waste_app().await;
    let bare = id_of(&create_bin(&app, "BARE").await);
    let measured = id_of(&create_bin(&app, "MEASURED").await);
    set_fill(&app, measured, Some(0.756), Some(1), None).await;

    let body = states_by_ids(&app, &[bare, measured]).await;

    assert_eq!(body[bare.to_string()]["fill_state"], "unknown");
    assert!(body[bare.to_string()]["fill_percent"].is_null());
    let state = &body[measured.to_string()];
    assert_eq!(state["fill_state"], "normal");
    assert_eq!(state["fill_percent"], 76);
    assert!(state["fill_measured_at"].is_string());
    assert!(state["last_emptied_at"].is_null());
}

#[tokio::test]
async fn states_leave_out_bins_where_waste_is_off() {
    let app = waste_app().await;
    let sub_unit = child_org(&app, "Bezirk Nord", ROOT_ORG_ID).await;
    set_module(&app, sub_unit, KEY, false, false).await;
    let active = id_of(&create_bin(&app, "ACTIVE").await);
    let inactive = insert_bin(&app, "INACTIVE", sub_unit).await;

    let body = states_by_ids(&app, &[active, inactive]).await;

    assert_eq!(body.as_object().unwrap().len(), 1);
    assert!(body.get(active.to_string()).is_some());
}

#[tokio::test]
async fn deleting_a_bin_removes_its_state_row() {
    let app = waste_app().await;
    let bin = id_of(&create_bin(&app, "GONE").await);
    set_fill(&app, bin, Some(0.5), Some(1), None).await;
    let rows = |pool| async move {
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM waste_bin_states WHERE bin_id = $1")
            .bind(bin)
            .fetch_one(&pool)
            .await
            .unwrap()
    };
    assert_eq!(rows(app.db_pool.clone()).await, 1);

    let res = app.delete(&format!("/api/v1/bins/{bin}")).await;

    assert_eq!(res.status(), 204);
    assert_eq!(rows(app.db_pool.clone()).await, 0);
}

#[tokio::test]
async fn states_in_a_bbox_take_one_request() {
    let app = waste_app().await;
    let inside = id_of(&create_bin(&app, "INSIDE").await);
    let outside = insert_bin(&app, "OUTSIDE", ROOT_ORG_ID).await;
    sqlx::query("UPDATE bins SET latitude = 10, longitude = 10 WHERE id = $1")
        .bind(outside)
        .execute(&app.db_pool)
        .await
        .unwrap();

    let res = app
        .get("/api/v1/waste/bins/states?bbox=54.7,9.4,54.8,9.5")
        .await;
    assert_eq!(res.status(), 200);
    let body: Value = res.json().await.unwrap();

    assert_eq!(body.as_object().unwrap().len(), 1);
    assert_eq!(body[inside.to_string()]["fill_state"], "unknown");

    let res = app.get("/api/v1/waste/bins/states?bbox=1,2,3").await;
    assert_eq!(res.status(), 400);
}

#[tokio::test]
async fn a_thousand_and_one_ids_are_400() {
    let app = waste_app().await;
    let ids: Vec<Uuid> = (0..1001).map(|_| Uuid::new_v4()).collect();

    let res = app
        .post_json("/api/v1/waste/bins/states", &json!({ "ids": ids }))
        .await;

    assert_eq!(res.status(), 400);
}

#[tokio::test]
async fn fill_state_follows_the_threshold_of_the_bins_organization() {
    let app = waste_app().await;
    let sub_unit = child_org(&app, "Bezirk Nord", ROOT_ORG_ID).await;
    set_module(&app, sub_unit, KEY, true, true).await;
    for (org, threshold) in [(ROOT_ORG_ID, 60), (sub_unit, 90)] {
        let res = app
            .put_json(
                &format!("/api/v1/organizations/{org}/settings/waste"),
                &json!({ "full_threshold": threshold }),
            )
            .await;
        assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
    }
    let in_root = id_of(&create_bin(&app, "ROOT-85").await);
    let in_sub_unit = insert_bin(&app, "SUB-85", sub_unit).await;
    set_fill(&app, in_root, Some(0.85), Some(1), None).await;
    set_fill(&app, in_sub_unit, Some(0.85), Some(1), None).await;

    let body = states_by_ids(&app, &[in_root, in_sub_unit]).await;

    assert_eq!(body[in_root.to_string()]["fill_state"], "full");
    assert_eq!(body[in_root.to_string()]["fill_percent"], 85);
    assert_eq!(body[in_sub_unit.to_string()]["fill_state"], "normal");
    assert_eq!(body[in_sub_unit.to_string()]["fill_percent"], 85);
}
