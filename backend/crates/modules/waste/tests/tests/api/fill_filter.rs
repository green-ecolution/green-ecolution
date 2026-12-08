use serde_json::{Value, json};

use crate::helpers::{KEY, create_bin, id_of, insert_bin, set_fill, waste_app};
use testkit::{ROOT_ORG_ID, TestApp, child_org, set_module};

async fn list(app: &TestApp, query: &str) -> Value {
    let res = app.get(&format!("/api/v1/bins{query}")).await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
    res.json().await.unwrap()
}

fn numbers(list: &Value) -> Vec<String> {
    list["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["number"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
#[ignore = "fill filter arrives in GECO-44 Task 5"]
async fn the_list_filters_by_fill_state() {
    let app = waste_app().await;
    let full = id_of(&create_bin(&app, "FULL").await);
    let normal = id_of(&create_bin(&app, "NORMAL").await);
    let empty = id_of(&create_bin(&app, "EMPTY").await);
    create_bin(&app, "NEVER").await;
    let stale = id_of(&create_bin(&app, "STALE").await);
    set_fill(&app, full, Some(0.9), Some(1), None).await;
    set_fill(&app, normal, Some(0.3), Some(1), Some(5)).await;
    set_fill(&app, empty, Some(0.9), Some(2), Some(1)).await;
    set_fill(&app, stale, Some(0.9), Some(24 * 60), None).await;

    assert_eq!(
        numbers(&list(&app, "?waste.fill_state=full").await),
        ["FULL"]
    );
    assert_eq!(
        numbers(&list(&app, "?waste.fill_state=normal").await),
        ["NORMAL"]
    );
    assert_eq!(
        numbers(&list(&app, "?waste.fill_state=empty").await),
        ["EMPTY"]
    );
    assert_eq!(
        numbers(&list(&app, "?waste.fill_state=unknown").await),
        ["NEVER", "STALE"]
    );
    assert_eq!(
        numbers(
            &list(
                &app,
                &format!("?waste.fill_state=full&organization_id={ROOT_ORG_ID}")
            )
            .await
        ),
        ["FULL"]
    );
}

/// A sub-unit with its own full threshold judges its bins by that threshold, whoever asks.
#[tokio::test]
#[ignore = "fill filter arrives in GECO-44 Task 5"]
async fn the_fill_state_filter_judges_every_bin_by_its_own_organizations_rules() {
    let app = waste_app().await;
    let sub_unit = child_org(&app, "Bezirk Nord", ROOT_ORG_ID).await;
    set_module(&app, sub_unit, KEY, true, true).await;
    let res = app
        .put_json(
            &format!("/api/v1/organizations/{sub_unit}/settings/waste"),
            &json!({ "full_threshold": 90 }),
        )
        .await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
    let in_root = id_of(&create_bin(&app, "ROOT-85").await);
    let in_sub_unit = insert_bin(&app, "SUB-85", sub_unit).await;
    set_fill(&app, in_root, Some(0.85), Some(1), None).await;
    set_fill(&app, in_sub_unit, Some(0.85), Some(1), None).await;

    assert_eq!(
        numbers(&list(&app, "?waste.fill_state=full").await),
        ["ROOT-85"]
    );
    assert_eq!(
        numbers(&list(&app, "?waste.fill_state=normal").await),
        ["SUB-85"]
    );
}
