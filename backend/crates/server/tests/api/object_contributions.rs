use std::collections::BTreeSet;

use serde_json::{Value, json};
use uuid::Uuid;

use testkit::{
    ROOT_ORG_ID, TestApp, TestAppBuilder, child_org, insert_org, seed_user_in_org, set_module,
    test_module::{ChoreModule, StockModule},
};

use crate::helpers::insert_sensor_with_model;

const BBOX: &str = "54.0,9.0,55.0,10.0";

fn modules() -> Vec<Box<dyn module_kit::module::Module>> {
    vec![Box::new(StockModule), Box::new(ChoreModule)]
}

async fn app() -> TestApp {
    TestAppBuilder::new(modules()).spawn().await
}

/// A tenant with stock switched on and chore as given.
async fn tenant(app: &TestApp, name: &str, chore: bool) -> Uuid {
    let tenant = child_org(app, name, ROOT_ORG_ID).await;
    switch(app, tenant, chore).await;
    tenant
}

async fn switch(app: &TestApp, org: Uuid, chore: bool) {
    set_module(app, org, "stock", true, true).await;
    set_module(app, org, "chore", true, chore).await;
}

async fn item_at(app: &TestApp, org: Uuid, number: &str, lat: f64, lng: f64) -> Uuid {
    let res = app
        .post_json(
            "/api/v1/stock/items",
            &json!({ "organization_id": org, "number": number, "latitude": lat, "longitude": lng }),
        )
        .await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());
    id_of(res).await
}

async fn item(app: &TestApp, org: Uuid, number: &str) -> Uuid {
    item_at(app, org, number, 54.79, 9.44).await
}

async fn crew(app: &TestApp, org: Uuid) -> Uuid {
    let res = app
        .post_json("/api/v1/chore/crews", &json!({ "organization_id": org }))
        .await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());
    id_of(res).await
}

async fn assign(app: &TestApp, crew: Uuid, items: &[Uuid]) -> reqwest::Response {
    app.put_json(
        &format!("/api/v1/chore/crews/{crew}/items"),
        &json!({ "item_ids": items }),
    )
    .await
}

async fn crew_with(app: &TestApp, org: Uuid, items: &[Uuid]) -> Uuid {
    let crew = crew(app, org).await;
    let res = assign(app, crew, items).await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
    crew
}

async fn set_due(app: &TestApp, item: Uuid, due_in_hours: i32) {
    let res = app
        .put_json(
            &format!("/api/v1/chore/items/{item}/state"),
            &json!({ "status": "open", "due_in_hours": due_in_hours }),
        )
        .await;
    assert_eq!(res.status(), 204, "{}", res.text().await.unwrap());
}

/// For organizations where chore is off and the API refuses the write.
async fn insert_state(app: &TestApp, item: Uuid, due_in_hours: i32) {
    sqlx::query(
        "INSERT INTO chore_item_states (item_id, status, due_at)
         VALUES ($1, 'open', now() + make_interval(hours => $2))",
    )
    .bind(item)
    .bind(due_in_hours)
    .execute(&app.db_pool)
    .await
    .unwrap();
}

async fn late_after(app: &TestApp, org: Uuid, hours: i32) {
    sqlx::query("INSERT INTO chore_settings (organization_id, late_after_hours) VALUES ($1, $2)")
        .bind(org)
        .bind(hours)
        .execute(&app.db_pool)
        .await
        .unwrap();
}

async fn transfer_item(app: &TestApp, item: Uuid, to: Uuid) -> reqwest::Response {
    app.patch_json(
        &format!("/api/v1/stock/items/{item}/organization"),
        &json!({ "organization_id": to }),
    )
    .await
}

async fn id_of(res: reqwest::Response) -> Uuid {
    res.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap()
}

async fn org_of(app: &TestApp, item: Uuid) -> Uuid {
    sqlx::query_scalar("SELECT organization_id FROM stock_items WHERE id = $1")
        .bind(item)
        .fetch_one(&app.db_pool)
        .await
        .unwrap()
}

async fn crew_org(app: &TestApp, crew: Uuid) -> Uuid {
    sqlx::query_scalar("SELECT organization_id FROM chore_crews WHERE id = $1")
        .bind(crew)
        .fetch_one(&app.db_pool)
        .await
        .unwrap()
}

async fn crew_of(app: &TestApp, item: Uuid) -> Option<Uuid> {
    sqlx::query_scalar::<_, Option<Uuid>>(
        "SELECT crew_id FROM chore_item_states WHERE item_id = $1",
    )
    .bind(item)
    .fetch_optional(&app.db_pool)
    .await
    .unwrap()
    .flatten()
}

async fn item_count(app: &TestApp, crew: Uuid) -> i32 {
    sqlx::query_scalar("SELECT item_count FROM chore_crews WHERE id = $1")
        .bind(crew)
        .fetch_one(&app.db_pool)
        .await
        .unwrap()
}

async fn code_of(res: reqwest::Response, status: u16) -> String {
    assert_eq!(res.status(), status);
    res.json::<Value>().await.unwrap()["code"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn ids(list: &Value) -> BTreeSet<Uuid> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["id"].as_str().unwrap().parse().unwrap())
        .collect()
}

fn set(items: &[Uuid]) -> BTreeSet<Uuid> {
    items.iter().copied().collect()
}

async fn list(app: &TestApp, query: &str) -> Value {
    let res = app.get(&format!("/api/v1/stock/items?{query}")).await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
    res.json().await.unwrap()
}

async fn markers(app: &TestApp, query: &str) -> BTreeSet<Uuid> {
    let res = app
        .get(&format!("/api/v1/stock/items/markers?bbox={BBOX}{query}"))
        .await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
    ids(&res.json().await.unwrap())
}

/// Three tenants: `a` judges late after the default 24 h, `b` after 6 h,
/// chore is off in `c`. Every item lies inside `BBOX`.
struct Across {
    a_late: Uuid,
    a_ok: Uuid,
    a_unknown: Uuid,
    b_late: Uuid,
    b_ok: Uuid,
}

async fn seed_across(app: &TestApp) -> Across {
    let a = tenant(app, "A", true).await;
    let b = tenant(app, "B", true).await;
    let c = tenant(app, "C", false).await;
    late_after(app, b, 6).await;

    let a_late = item(app, a, "A-1").await;
    let a_ok = item(app, a, "A-2").await;
    let a_unknown = item(app, a, "A-3").await;
    let b_late = item(app, b, "B-1").await;
    let b_ok = item(app, b, "B-2").await;
    let c_overdue = item(app, c, "C-1").await;
    item(app, c, "C-2").await;
    set_due(app, a_late, -30).await;
    set_due(app, a_ok, -10).await;
    set_due(app, b_late, -10).await;
    set_due(app, b_ok, -2).await;
    insert_state(app, c_overdue, -100).await;

    Across {
        a_late,
        a_ok,
        a_unknown,
        b_late,
        b_ok,
    }
}

#[tokio::test]
async fn a_task_reads_items_through_the_inventory_port() {
    let app = app().await;
    let a = tenant(&app, "A", true).await;
    let first = item(&app, a, "A-1").await;
    let second = item(&app, a, "A-2").await;
    let crew = crew(&app, a).await;

    let res = assign(&app, crew, &[first, second]).await;

    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["item_count"], 2);
    let numbers: BTreeSet<&str> = body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["number"].as_str().unwrap())
        .collect();
    assert_eq!(numbers, BTreeSet::from(["A-1", "A-2"]));
    assert_eq!(
        assign(&app, crew, &[Uuid::now_v7()]).await.status(),
        404,
        "an id the inventory does not know"
    );
}

#[tokio::test]
async fn transferring_an_item_in_a_crew_is_refused_while_chore_is_active() {
    let app = app().await;
    let a = tenant(&app, "A", true).await;
    let b = tenant(&app, "B", true).await;
    let in_crew = item(&app, a, "A-1").await;
    let free = item(&app, a, "A-2").await;
    crew_with(&app, a, &[in_crew]).await;

    let res = transfer_item(&app, in_crew, b).await;

    assert_eq!(code_of(res, 409).await, "chore.item.in_crew");
    assert_eq!(org_of(&app, in_crew).await, a);
    assert_eq!(transfer_item(&app, free, b).await.status(), 204);
    assert_eq!(org_of(&app, free).await, b);
}

#[tokio::test]
async fn while_chore_is_off_the_item_leaves_its_crew_and_moves() {
    let app = app().await;
    let a = tenant(&app, "A", true).await;
    let b = tenant(&app, "B", true).await;
    let moving = item(&app, a, "A-1").await;
    let staying = item(&app, a, "A-2").await;
    let crew = crew_with(&app, a, &[moving, staying]).await;
    switch(&app, a, false).await;

    let res = transfer_item(&app, moving, b).await;

    assert_eq!(res.status(), 204, "{}", res.text().await.unwrap());
    assert_eq!(org_of(&app, moving).await, b);
    assert_eq!(crew_of(&app, moving).await, None);
    assert_eq!(crew_of(&app, staying).await, Some(crew));
    assert_eq!(item_count(&app, crew).await, 1);
}

#[tokio::test]
async fn moving_a_crew_moves_its_items_without_a_veto() {
    let app = app().await;
    let a = tenant(&app, "A", true).await;
    let b = tenant(&app, "B", true).await;
    let first = item(&app, a, "A-1").await;
    let second = item(&app, a, "A-2").await;
    let crew = crew_with(&app, a, &[first, second]).await;

    let res = app
        .patch_json(
            &format!("/api/v1/chore/crews/{crew}/organization"),
            &json!({ "organization_id": b }),
        )
        .await;

    assert_eq!(res.status(), 204, "{}", res.text().await.unwrap());
    assert_eq!(crew_org(&app, crew).await, b);
    assert_eq!(org_of(&app, first).await, b);
    assert_eq!(org_of(&app, second).await, b);
    assert_eq!(crew_of(&app, first).await, Some(crew));
    assert_eq!(item_count(&app, crew).await, 2);
}

#[tokio::test]
async fn deleting_an_item_recounts_its_crew_and_frees_its_sensor() {
    let app = app().await;
    let a = tenant(&app, "A", true).await;
    let doomed = item(&app, a, "A-1").await;
    let kept = item(&app, a, "A-2").await;
    let crew = crew_with(&app, a, &[doomed, kept]).await;
    let model: Uuid = sqlx::query_scalar("SELECT id FROM sensor_models ORDER BY name LIMIT 1")
        .fetch_one(&app.db_pool)
        .await
        .unwrap();
    insert_sensor_with_model(&app, "eui-stock-item", model, true).await;
    sqlx::query(
        "INSERT INTO sensor_attachments (sensor_id, module_key, target_kind, target_id)
         VALUES ('eui-stock-item', 'stock', 'item', $1)",
    )
    .bind(doomed)
    .execute(&app.db_pool)
    .await
    .unwrap();

    let res = app.delete(&format!("/api/v1/stock/items/{doomed}")).await;

    assert_eq!(res.status(), 204, "{}", res.text().await.unwrap());
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM stock_items WHERE id = $1")
        .bind(doomed)
        .fetch_one(&app.db_pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
    assert_eq!(item_count(&app, crew).await, 1);
    let attached: i64 =
        sqlx::query_scalar("SELECT count(*) FROM sensor_attachments WHERE sensor_id = $1")
            .bind("eui-stock-item")
            .fetch_one(&app.db_pool)
            .await
            .unwrap();
    assert_eq!(attached, 0, "the core freed the sensor");
}

#[tokio::test]
async fn deleting_an_item_while_chore_is_off_still_recounts_its_crew() {
    let app = app().await;
    let a = tenant(&app, "A", true).await;
    let doomed = item(&app, a, "A-1").await;
    let kept = item(&app, a, "A-2").await;
    let crew = crew_with(&app, a, &[doomed, kept]).await;
    switch(&app, a, false).await;

    let res = app.delete(&format!("/api/v1/stock/items/{doomed}")).await;

    assert_eq!(res.status(), 204, "{}", res.text().await.unwrap());
    assert_eq!(item_count(&app, crew).await, 1);
}

#[tokio::test]
async fn state_by_ids_leaves_out_organizations_without_chore() {
    let app = app().await;
    let a = tenant(&app, "A", true).await;
    let b = tenant(&app, "B", false).await;
    let seen = item(&app, a, "A-1").await;
    let hidden = item(&app, b, "B-1").await;
    let crew = crew_with(&app, a, &[seen]).await;
    set_due(&app, seen, -30).await;
    insert_state(&app, hidden, -30).await;

    let res = app
        .post_json(
            "/api/v1/chore/items/states",
            &json!({ "ids": [seen, hidden, Uuid::now_v7()] }),
        )
        .await;

    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
    let body: Value = res.json().await.unwrap();
    assert_eq!(
        body,
        json!({ seen.to_string(): { "status": "late", "crew_id": crew } })
    );
    let too_many: Vec<Uuid> = (0..1001).map(|_| Uuid::now_v7()).collect();
    let res = app
        .post_json("/api/v1/chore/items/states", &json!({ "ids": too_many }))
        .await;
    assert_eq!(code_of(res, 400).await, "request.validation_failed");
}

#[tokio::test]
async fn state_in_a_bbox_takes_one_request() {
    let app = app().await;
    let a = tenant(&app, "A", true).await;
    let late = item_at(&app, a, "A-1", 54.5, 9.5).await;
    let fresh = item_at(&app, a, "A-2", 54.6, 9.6).await;
    let outside = item_at(&app, a, "A-3", 53.5, 9.5).await;
    set_due(&app, late, -30).await;
    set_due(&app, fresh, 5).await;
    set_due(&app, outside, -30).await;

    let res = app
        .get(&format!("/api/v1/chore/items/states?bbox={BBOX}"))
        .await;

    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
    let body: Value = res.json().await.unwrap();
    assert_eq!(
        body,
        json!({
            late.to_string(): { "status": "late", "crew_id": null },
            fresh.to_string(): { "status": "ok", "crew_id": null },
        })
    );
}

#[tokio::test]
async fn a_filter_counts_right_across_organizations_with_their_own_threshold() {
    let app = app().await;
    let s = seed_across(&app).await;

    let page = list(&app, "chore.status=late&per_page=1").await;
    assert_eq!(page["items"].as_array().unwrap().len(), 1);
    assert_eq!(page["total"], 2);
    assert_eq!(page["total_unfiltered"], 7);

    let all = |q: &'static str| {
        let app = &app;
        async move { ids(&list(app, q).await["items"]) }
    };
    assert_eq!(all("chore.status=late").await, set(&[s.a_late, s.b_late]));
    assert_eq!(all("chore.status=ok").await, set(&[s.a_ok, s.b_ok]));
    assert_eq!(all("chore.status=unknown").await, set(&[s.a_unknown]));
    assert_eq!(
        all("chore.status=late&chore.status=unknown").await,
        set(&[s.a_late, s.b_late, s.a_unknown])
    );
    assert_eq!(list(&app, "").await["total"], 7);
}

#[tokio::test]
async fn markers_apply_the_same_filter() {
    let app = app().await;
    let s = seed_across(&app).await;

    assert_eq!(markers(&app, "").await.len(), 7);
    assert_eq!(
        markers(&app, "&chore.status=late").await,
        set(&[s.a_late, s.b_late])
    );
    assert_eq!(
        markers(&app, "&chore.status=unknown").await,
        set(&[s.a_unknown])
    );
}

#[tokio::test]
async fn an_unknown_filter_is_400_filter_unknown() {
    let app = app().await;
    tenant(&app, "A", true).await;

    let res = app.get("/api/v1/stock/items?chore.colour=red").await;
    assert_eq!(code_of(res, 400).await, "filter.unknown");

    let res = app.get("/api/v1/stock/items?chore.status=soon").await;
    assert_eq!(code_of(res, 400).await, "request.validation_failed");
}

#[tokio::test]
async fn a_filter_of_a_task_active_nowhere_visible_is_400_filter_inactive() {
    let (harness, app) = testkit::auth::spawn_with_auth(modules()).await;
    let a = insert_org(&app, ROOT_ORG_ID, "A").await;
    let b = insert_org(&app, ROOT_ORG_ID, "B").await;
    switch(&app, a, true).await;
    switch(&app, b, false).await;
    let (_, reader) = seed_user_in_org(&harness, &app, b, "Lesen", &["stock_item:read"]).await;
    let (_, stranger) = seed_user_in_org(&harness, &app, b, "Fremd", &["vehicle:read"]).await;
    let query = "/api/v1/stock/items?chore.status=late";

    let res = app.get_with_bearer(query, &reader).await;
    assert_eq!(code_of(res, 400).await, "filter.inactive");

    let res = app.get_with_bearer(query, &stranger).await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["total"], 0);
    assert_eq!(body["items"], json!([]));
}

#[tokio::test]
async fn an_item_without_a_state_row_is_unknown_and_creating_writes_none() {
    let app = app().await;
    let a = tenant(&app, "A", true).await;

    let fresh = item(&app, a, "A-1").await;

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM chore_item_states")
        .fetch_one(&app.db_pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
    let res = app
        .post_json("/api/v1/chore/items/states", &json!({ "ids": [fresh] }))
        .await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
    let body: Value = res.json().await.unwrap();
    assert_eq!(
        body,
        json!({ fresh.to_string(): { "status": "unknown", "crew_id": null } })
    );
    assert_eq!(
        ids(&list(&app, "chore.status=unknown").await["items"]),
        set(&[fresh])
    );
}

/// A due date at a fixed offset from one shared instant, so two items can tie.
async fn due_at(app: &TestApp, item: Uuid, hours: i32) {
    sqlx::query(
        "INSERT INTO chore_item_states (item_id, status, due_at)
         VALUES ($1, 'open', timestamptz '2026-01-01 00:00:00+00' + make_interval(hours => $2))",
    )
    .bind(item)
    .bind(hours)
    .execute(&app.db_pool)
    .await
    .unwrap();
}

fn in_order(list: &Value) -> Vec<Uuid> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["id"].as_str().unwrap().parse().unwrap())
        .collect()
}

fn numbers(list: &Value) -> Vec<String> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["number"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn sorts_by_a_task_key_nulls_last() {
    let app = app().await;
    let a = tenant(&app, "A", true).await;
    let soon = item(&app, a, "A-1").await;
    let overdue = item(&app, a, "A-2").await;
    let without = item(&app, a, "A-3").await;
    let later = item(&app, a, "A-4").await;
    due_at(&app, soon, 5).await;
    due_at(&app, overdue, -30).await;
    due_at(&app, later, 50).await;

    let asc = list(&app, "sort=chore.due&order=asc").await;
    let desc = list(&app, "sort=chore.due&order=desc").await;

    assert_eq!(in_order(&asc["items"]), vec![overdue, soon, later, without]);
    assert_eq!(
        in_order(&desc["items"]),
        vec![later, soon, overdue, without]
    );
    assert_eq!(asc["total"], 4);
    assert_eq!(asc["total_unfiltered"], 4);
}

#[tokio::test]
async fn ties_break_by_id_across_pages() {
    let app = app().await;
    let a = tenant(&app, "A", true).await;
    let mut tied = Vec::new();
    for _ in 0..3 {
        let id = item(&app, a, "same").await;
        due_at(&app, id, 1).await;
        tied.push(id);
    }
    let first = item(&app, a, "same").await;
    due_at(&app, first, -1).await;
    let mut without = Vec::new();
    for _ in 0..3 {
        without.push(item(&app, a, "same").await);
    }
    tied.sort();
    without.sort();

    let mut seen = Vec::new();
    for page in 1..=4 {
        let body = list(&app, &format!("sort=chore.due&per_page=2&page={page}")).await;
        assert_eq!(body["total"], 7);
        seen.extend(in_order(&body["items"]));
    }

    let mut expected = vec![first];
    expected.extend(tied);
    expected.extend(without);
    assert_eq!(seen, expected);
}

#[tokio::test]
async fn a_key_in_an_organization_without_the_task_sorts_as_none() {
    let app = app().await;
    let a = tenant(&app, "A", true).await;
    let c = tenant(&app, "C", false).await;
    let early_elsewhere = item(&app, c, "C-1").await;
    let late_here = item(&app, a, "Z-1").await;
    due_at(&app, early_elsewhere, -100).await;
    due_at(&app, late_here, 100).await;

    let body = list(&app, "sort=chore.due").await;

    assert_eq!(in_order(&body["items"]), vec![late_here, early_elsewhere]);
}

#[tokio::test]
async fn a_task_sort_combines_with_a_task_filter() {
    let app = app().await;
    let s = seed_across(&app).await;

    let body = list(&app, "chore.status=late&sort=chore.due&order=desc").await;

    assert_eq!(in_order(&body["items"]), vec![s.b_late, s.a_late]);
    assert_eq!(body["total"], 2);
    assert_eq!(body["total_unfiltered"], 7);
}

#[tokio::test]
async fn an_unknown_sort_is_400() {
    let app = app().await;
    tenant(&app, "A", true).await;

    for sort in ["chore.colour", "other.due"] {
        let res = app.get(&format!("/api/v1/stock/items?sort={sort}")).await;
        assert_eq!(code_of(res, 400).await, "sort.unknown", "{sort}");
    }
    for sort in ["colour", "Bad.due", "chore."] {
        let res = app.get(&format!("/api/v1/stock/items?sort={sort}")).await;
        assert_eq!(
            code_of(res, 400).await,
            "request.malformed_query_parameter",
            "{sort}"
        );
    }
}

#[tokio::test]
async fn an_inactive_task_sort_is_400() {
    let (harness, app) = testkit::auth::spawn_with_auth(modules()).await;
    let a = insert_org(&app, ROOT_ORG_ID, "A").await;
    let b = insert_org(&app, ROOT_ORG_ID, "B").await;
    switch(&app, a, true).await;
    switch(&app, b, false).await;
    let (_, reader) = seed_user_in_org(&harness, &app, b, "Lesen", &["stock_item:read"]).await;
    let (_, both) = seed_user_in_org(&harness, &app, a, "Beide", &["stock_item:read"]).await;
    let query = "/api/v1/stock/items?sort=chore.due";

    let res = app.get_with_bearer(query, &reader).await;
    assert_eq!(code_of(res, 400).await, "sort.inactive");

    let res = app.get_with_bearer(query, &both).await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
}

#[tokio::test]
async fn the_inventory_own_sorts_still_work() {
    let app = app().await;
    let a = tenant(&app, "A", true).await;
    for number in ["B", "C", "A"] {
        item(&app, a, number).await;
    }

    let default = list(&app, "").await;
    let asc = list(&app, "sort=number").await;
    let desc = list(&app, "sort=number&order=desc").await;

    assert_eq!(numbers(&default["items"]), ["A", "B", "C"]);
    assert_eq!(numbers(&asc["items"]), ["A", "B", "C"]);
    assert_eq!(numbers(&desc["items"]), ["C", "B", "A"]);
}
