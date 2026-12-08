use std::collections::BTreeSet;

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

#[tokio::test]
async fn full_counts_right_across_two_thresholds() {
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
    let mut ids = Vec::new();
    for (number, fraction) in [("R-95", 0.95), ("R-85", 0.85), ("R-30", 0.3)] {
        let id = id_of(&create_bin(&app, number).await);
        set_fill(&app, id, Some(fraction), Some(1), None).await;
        ids.push(id);
    }
    for (number, fraction) in [("S-95", 0.95), ("S-85", 0.85)] {
        let id = insert_bin(&app, number, sub_unit).await;
        set_fill(&app, id, Some(fraction), Some(1), None).await;
        ids.push(id);
    }

    let page = list(&app, "?waste.fill_state=full&per_page=2&page=1").await;

    assert_eq!(page["data"].as_array().unwrap().len(), 2);
    assert_eq!(page["pagination"]["total_records"], 3, "{page}");
    assert_eq!(page["pagination"]["total_unfiltered"], 5, "{page}");

    let res = app
        .post_json("/api/v1/waste/bins/states", &json!({ "ids": ids }))
        .await;
    let states: Value = res.json().await.unwrap();
    let all = list(&app, "?per_page=100").await;
    for state in ["empty", "normal", "full", "unknown"] {
        let listed: BTreeSet<String> =
            numbers(&list(&app, &format!("?waste.fill_state={state}&per_page=100")).await)
                .into_iter()
                .collect();
        let labelled: BTreeSet<String> = all["data"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|b| states[b["id"].as_str().unwrap()]["fill_state"] == state)
            .map(|b| b["number"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(listed, labelled, "filter and label disagree for {state}");
    }
}

#[tokio::test]
async fn unknown_matches_bins_without_row_and_stale_ones() {
    let app = waste_app().await;
    create_bin(&app, "NEVER").await;
    let stale = id_of(&create_bin(&app, "STALE").await);
    let fresh = id_of(&create_bin(&app, "FRESH").await);
    set_fill(&app, stale, Some(0.5), Some(24 * 60), None).await;
    set_fill(&app, fresh, Some(0.5), Some(1), None).await;

    assert_eq!(
        numbers(&list(&app, "?waste.fill_state=unknown").await),
        ["NEVER", "STALE"]
    );
}

#[tokio::test]
async fn empty_needs_an_emptying_after_a_fresh_reading() {
    let app = waste_app().await;
    let emptied_after = id_of(&create_bin(&app, "AFTER").await);
    let emptied_before = id_of(&create_bin(&app, "BEFORE").await);
    let never_emptied = id_of(&create_bin(&app, "NEVER").await);
    set_fill(&app, emptied_after, Some(0.9), Some(3), Some(1)).await;
    set_fill(&app, emptied_before, Some(0.9), Some(1), Some(3)).await;
    set_fill(&app, never_emptied, Some(0.9), Some(1), None).await;

    assert_eq!(
        numbers(&list(&app, "?waste.fill_state=empty").await),
        ["AFTER"]
    );
}

#[tokio::test]
async fn two_values_are_either() {
    let app = waste_app().await;
    let full = id_of(&create_bin(&app, "FULL").await);
    let normal = id_of(&create_bin(&app, "NORMAL").await);
    create_bin(&app, "NEVER").await;
    set_fill(&app, full, Some(0.9), Some(1), None).await;
    set_fill(&app, normal, Some(0.3), Some(1), None).await;

    assert_eq!(
        numbers(&list(&app, "?waste.fill_state=full&waste.fill_state=unknown").await),
        ["FULL", "NEVER"]
    );
}

#[tokio::test]
async fn a_bad_value_is_400() {
    let app = waste_app().await;

    let res = app.get("/api/v1/bins?waste.fill_state=overflowing").await;

    assert_eq!(res.status(), 400);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["code"], "request.validation_failed");
}

#[tokio::test]
async fn the_filter_of_an_inactive_waste_is_400_filter_inactive() {
    let app = waste_app().await;
    set_module(&app, ROOT_ORG_ID, KEY, true, false).await;

    let res = app.get("/api/v1/bins?waste.fill_state=full").await;

    assert_eq!(res.status(), 400);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["code"], "filter.inactive");
}
