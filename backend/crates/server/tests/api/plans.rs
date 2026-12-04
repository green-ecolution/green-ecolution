use crate::helpers::{create_thing, spawn_active, spawn_active_with_routing};
use testkit::test_module::THING_LOAD;
use testkit::{ROOT_ORG_ID, child_org};

async fn create_transporter(app: &testkit::TestApp) -> serde_json::Value {
    let body = serde_json::json!({
        "number_plate": "FL-GE 100",
        "description": "Sammelwagen",
        "capacities": { THING_LOAD: 5000.0 },
        "model": "MAN TGS",
        "availability": "available",
        "type": "transporter",
        "driving_license": "C",
        "height": 3.2, "width": 2.5, "length": 8.0, "weight": 12000.0
    });
    let resp = app.post_json("/api/v1/vehicles", &body).await;
    resp.json().await.unwrap()
}

async fn create_trailer(app: &testkit::TestApp) -> serde_json::Value {
    let body = serde_json::json!({
        "number_plate": "FL-GE 200",
        "description": "Anhaenger",
        "capacities": { THING_LOAD: 3000.0 },
        "model": "Trailer X",
        "availability": "available",
        "type": "trailer",
        "driving_license": "BE",
        "height": 2.0, "width": 2.0, "length": 5.0, "weight": 3000.0
    });
    let resp = app.post_json("/api/v1/vehicles", &body).await;
    resp.json().await.unwrap()
}

async fn create_stop(app: &testkit::TestApp) -> serde_json::Value {
    serde_json::json!(create_thing(app, ROOT_ORG_ID, "Teststopp").await)
}

fn plan_body(transporter_id: &str, stop_ids: Vec<&str>) -> serde_json::Value {
    serde_json::json!({
        "module": "test_module",
        "date": "2026-05-01T08:00:00Z",
        "description": "Tour Innenstadt",
        "transporter_id": transporter_id,
        "stops": stop_ids,
        "user_ids": []
    })
}

#[tokio::test]
async fn list_plans_returns_200() {
    let app = spawn_active().await;

    let response = app.get("/api/v1/plans?module=test_module").await;

    assert_eq!(response.status().as_u16(), 200);
}

#[tokio::test]
async fn list_plans_returns_empty_list() {
    let app = spawn_active().await;

    let response = app.get("/api/v1/plans?module=test_module").await;
    let body: serde_json::Value = response.json().await.unwrap();

    assert_eq!(body["data"].as_array().unwrap().len(), 0);
    assert_eq!(body["pagination"]["total_records"], 0);
}

#[tokio::test]
async fn get_plan_returns_404_for_nonexistent_id() {
    let app = spawn_active().await;

    let response = app
        .get(&format!("/api/v1/plans/{}", uuid::Uuid::now_v7()))
        .await;

    assert_eq!(response.status().as_u16(), 404);
}

#[tokio::test]
async fn create_plan_returns_201() {
    let app = spawn_active().await;

    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();

    let response = app
        .post_json("/api/v1/plans", &plan_body(tid, vec![]))
        .await;

    assert_eq!(response.status().as_u16(), 201);

    let plan: serde_json::Value = response.json().await.unwrap();
    assert_eq!(plan["description"], "Tour Innenstadt");
    assert_eq!(plan["status"], "planned");
    assert_eq!(plan["transporter"]["id"], tid);
}

#[tokio::test]
async fn create_plan_with_stops() {
    let app = spawn_active().await;

    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();
    let stop = create_stop(&app).await;
    let cid = stop.as_str().unwrap();

    let response = app
        .post_json("/api/v1/plans", &plan_body(tid, vec![cid]))
        .await;

    assert_eq!(response.status().as_u16(), 201);

    let plan: serde_json::Value = response.json().await.unwrap();
    assert_eq!(plan["stops"], serde_json::json!([cid]));
}

#[tokio::test]
async fn create_plan_with_trailer() {
    let app = spawn_active().await;

    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();
    let trailer = create_trailer(&app).await;
    let trailer_id = trailer["id"].as_str().unwrap();

    let mut body = plan_body(tid, vec![]);
    body["trailer_id"] = serde_json::json!(trailer_id);

    let response = app.post_json("/api/v1/plans", &body).await;

    assert_eq!(response.status().as_u16(), 201);

    let plan: serde_json::Value = response.json().await.unwrap();
    assert_eq!(plan["transporter"]["id"], tid);
    assert!(plan["trailer"].is_object());
    assert_eq!(plan["trailer"]["id"], trailer_id);
}

#[tokio::test]
async fn create_plan_with_invalid_date_returns_400() {
    let app = spawn_active().await;

    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();

    let body = serde_json::json!({
        "module": "test_module",
        "date": "not-a-date",
        "description": "Test",
        "transporter_id": tid,
        "stops": [],
        "user_ids": []
    });

    let response = app.post_json("/api/v1/plans", &body).await;

    assert_eq!(response.status().as_u16(), 400);
}

#[tokio::test]
async fn get_plan_returns_full_response() {
    let app = spawn_active().await;

    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();

    let create_resp = app
        .post_json("/api/v1/plans", &plan_body(tid, vec![]))
        .await;
    let created: serde_json::Value = create_resp.json().await.unwrap();
    let id = created["id"].as_str().unwrap();

    let response = app.get(&format!("/api/v1/plans/{}", id)).await;

    assert_eq!(response.status().as_u16(), 200);

    let plan: serde_json::Value = response.json().await.unwrap();
    assert_eq!(plan["description"], "Tour Innenstadt");
    assert_eq!(plan["transporter"]["number_plate"], "FL-GE 100");
}

#[tokio::test]
async fn update_plan_changes_description() {
    let app = spawn_active().await;

    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();

    let create_resp = app
        .post_json("/api/v1/plans", &plan_body(tid, vec![]))
        .await;
    let created: serde_json::Value = create_resp.json().await.unwrap();
    let id = created["id"].as_str().unwrap();

    let update_body = serde_json::json!({
        "date": "2026-05-01T08:00:00Z",
        "description": "Aktualisiert",
        "status": "active",
        "transporter_id": tid,
        "stops": [],
        "user_ids": [],
        "cancellation_note": ""
    });

    let response = app
        .put_json(&format!("/api/v1/plans/{}", id), &update_body)
        .await;

    assert_eq!(response.status().as_u16(), 200);

    let plan: serde_json::Value = response.json().await.unwrap();
    assert_eq!(plan["description"], "Aktualisiert");
    assert_eq!(plan["status"], "active");
}

#[tokio::test]
async fn delete_plan_returns_204() {
    let app = spawn_active().await;

    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();

    let create_resp = app
        .post_json("/api/v1/plans", &plan_body(tid, vec![]))
        .await;
    let created: serde_json::Value = create_resp.json().await.unwrap();
    let id = created["id"].as_str().unwrap();

    let response = app.delete(&format!("/api/v1/plans/{}", id)).await;
    assert_eq!(response.status().as_u16(), 204);

    let get_resp = app.get(&format!("/api/v1/plans/{}", id)).await;
    assert_eq!(get_resp.status().as_u16(), 404);
}

#[tokio::test]
async fn list_plans_respects_pagination() {
    let app = spawn_active().await;

    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();

    for _ in 0..5 {
        app.post_json("/api/v1/plans", &plan_body(tid, vec![]))
            .await;
    }

    let response = app
        .get("/api/v1/plans?module=test_module&page=1&per_page=2")
        .await;
    let body: serde_json::Value = response.json().await.unwrap();

    assert_eq!(body["data"].as_array().unwrap().len(), 2);
    assert_eq!(body["pagination"]["total_records"], 5);
    assert_eq!(body["pagination"]["current_page"], 1);
    assert_eq!(body["pagination"]["total_pages"], 3);
}

#[tokio::test]
async fn list_plans_includes_resolved_vehicles() {
    let app = spawn_active().await;

    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();

    app.post_json("/api/v1/plans", &plan_body(tid, vec![]))
        .await;

    let response = app.get("/api/v1/plans?module=test_module").await;
    let body: serde_json::Value = response.json().await.unwrap();

    let plan = &body["data"][0];
    assert_eq!(plan["transporter"]["number_plate"], "FL-GE 100");
}

fn update_body_with_status(
    transporter_id: &str,
    stop_ids: Vec<&str>,
    status: &str,
    cancellation_note: &str,
    outcomes: serde_json::Value,
) -> serde_json::Value {
    serde_json::json!({
        "date": "2026-05-01T08:00:00Z",
        "description": "Tour Innenstadt",
        "status": status,
        "transporter_id": transporter_id,
        "stops": stop_ids,
        "user_ids": [],
        "cancellation_note": cancellation_note,
        "outcomes": outcomes,
    })
}

#[tokio::test]
async fn finish_without_an_outcome_per_stop_returns_400() {
    let app = spawn_active().await;

    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();
    let stop = create_stop(&app).await;
    let cid = stop.as_str().unwrap();

    let create_resp = app
        .post_json("/api/v1/plans", &plan_body(tid, vec![cid]))
        .await;
    let plan: serde_json::Value = create_resp.json().await.unwrap();
    let plan_id = plan["id"].as_str().unwrap();

    app.put_json(
        &format!("/api/v1/plans/{}", plan_id),
        &update_body_with_status(tid, vec![cid], "active", "", serde_json::json!([])),
    )
    .await;

    let finish_resp = app
        .put_json(
            &format!("/api/v1/plans/{}", plan_id),
            &update_body_with_status(tid, vec![cid], "finished", "", serde_json::json!([])),
        )
        .await;
    assert_eq!(finish_resp.status().as_u16(), 400);
    let error: serde_json::Value = finish_resp.json().await.unwrap();
    assert_eq!(error["code"], "plan.outcome_missing");
}

#[tokio::test]
async fn cancel_active_plan_with_note_succeeds() {
    let app = spawn_active().await;

    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();

    let create_resp = app
        .post_json("/api/v1/plans", &plan_body(tid, vec![]))
        .await;
    let plan: serde_json::Value = create_resp.json().await.unwrap();
    let plan_id = plan["id"].as_str().unwrap();

    app.put_json(
        &format!("/api/v1/plans/{}", plan_id),
        &update_body_with_status(tid, vec![], "active", "", serde_json::json!([])),
    )
    .await;

    let cancel_resp = app
        .put_json(
            &format!("/api/v1/plans/{}", plan_id),
            &update_body_with_status(tid, vec![], "canceled", "Wetter", serde_json::json!([])),
        )
        .await;
    assert_eq!(cancel_resp.status().as_u16(), 200);
    let body: serde_json::Value = cancel_resp.json().await.unwrap();
    assert_eq!(body["status"], "canceled");
}

#[tokio::test]
async fn preview_route_returns_503_when_routing_disabled() {
    let app = spawn_active().await;

    let response = app
        .post_json(
            "/api/v1/plans/route/preview",
            &serde_json::json!({
                "module": "test_module",
                "stops": ["0190a8e9-7c4f-7000-8000-000000000000"],
                "transporter_id": "0190a8e9-7c4f-7000-8000-000000000000"
            }),
        )
        .await;

    assert_eq!(response.status().as_u16(), 503);
    let body = response.text().await.unwrap_or_default();
    assert!(
        body.contains("routing"),
        "expected error body to mention routing, got: {body}"
    );
}

#[tokio::test]
async fn get_gpx_file_returns_503_when_routing_disabled() {
    let app = spawn_active().await;

    let response = app
        .get("/api/v1/plans/0190a8e9-7c4f-7000-8000-000000000000/route/gpx")
        .await;

    assert_eq!(response.status().as_u16(), 503);
    let body = response.text().await.unwrap_or_default();
    assert!(
        body.contains("routing"),
        "expected error body to mention routing, got: {body}"
    );
}

#[tokio::test]
async fn plan_roles_survive_unfavorable_vehicle_id_order() {
    let app = spawn_active().await;

    // Trailer first: its uuid v7 sorts before the transporter's, which used
    // to swap the roles in the positional ARRAY_AGG(DISTINCT ...) decoding.
    let trailer = create_trailer(&app).await;
    let trailer_id = trailer["id"].as_str().unwrap();
    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();
    let stop = create_stop(&app).await;
    let cid = stop.as_str().unwrap();

    let mut body = plan_body(tid, vec![cid]);
    body["trailer_id"] = serde_json::json!(trailer_id);
    let resp = app.post_json("/api/v1/plans", &body).await;
    assert_eq!(resp.status().as_u16(), 201);
    let plan: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(plan["transporter"]["id"], tid);
    assert_eq!(plan["trailer"]["id"], trailer_id);

    // Re-read must decode the same roles.
    let get = app
        .get(&format!("/api/v1/plans/{}", plan["id"].as_str().unwrap()))
        .await;
    let got: serde_json::Value = get.json().await.unwrap();
    assert_eq!(got["transporter"]["id"], tid);
    assert_eq!(got["trailer"]["id"], trailer_id);
}

#[tokio::test]
async fn list_plans_skips_plan_without_transporter() {
    let app = spawn_active().await;

    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();
    let stop = create_stop(&app).await;
    let cid = stop.as_str().unwrap();
    let created = app
        .post_json("/api/v1/plans", &plan_body(tid, vec![cid]))
        .await;
    assert_eq!(created.status().as_u16(), 201);

    // Data-integrity edge case: a plan without any vehicle join rows must not
    // take down the whole list endpoint.
    sqlx::query("INSERT INTO operation_plans (id, module_key, date, description, status, organization_id) VALUES ($1, 'test_module', '2026-05-01', 'kaputt', 'planned', '01980000-0000-7000-8000-000000000001')")
        .bind(uuid::Uuid::now_v7())
        .execute(&app.db_pool)
        .await
        .unwrap();

    let response = app.get("/api/v1/plans?module=test_module").await;
    assert_eq!(response.status().as_u16(), 200);
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(
        body["data"].as_array().unwrap().len(),
        1,
        "the transporter-less plan must be skipped, not panic the endpoint"
    );
}

#[tokio::test]
async fn finished_plan_keeps_its_outcomes_across_save() {
    use domain::operation_plan::{OperationPlanReader, OperationPlanWriter};
    use server::infra::pg_operation_plan::PgOperationPlanRepository;

    let app = spawn_active().await;

    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();
    let stop = create_stop(&app).await;
    let cid = stop.as_str().unwrap();

    let create_resp = app
        .post_json("/api/v1/plans", &plan_body(tid, vec![cid]))
        .await;
    let plan: serde_json::Value = create_resp.json().await.unwrap();
    let plan_id = plan["id"].as_str().unwrap();

    let activate = update_body_with_status(tid, vec![cid], "active", "", serde_json::json!([]));
    app.put_json(&format!("/api/v1/plans/{}", plan_id), &activate)
        .await;
    let finish = update_body_with_status(
        tid,
        vec![cid],
        "finished",
        "",
        serde_json::json!([{
            "stop": cid,
            "completed": true,
            "amount": 42.5
        }]),
    );
    let finish_resp = app
        .put_json(&format!("/api/v1/plans/{}", plan_id), &finish)
        .await;
    assert_eq!(finish_resp.status().as_u16(), 200);

    // A later aggregate save (any write path touching the plan) must not
    // reset the recorded consumption to the column default.
    let repo = PgOperationPlanRepository::new(app.db_pool.clone());
    let id = domain::Id::new(plan_id.parse().unwrap());
    let aggregate = repo.by_id(id).await.unwrap();
    repo.save(&aggregate).await.unwrap();

    let outcomes = repo.outcomes(id).await.unwrap();
    assert_eq!(outcomes.len(), 1);
    assert!(outcomes[0].completed);
    assert_eq!(
        outcomes[0].amount,
        Some(42.5),
        "the recorded amount must survive a re-save"
    );
}

#[tokio::test]
async fn plan_user_ids_round_trip() {
    let app = spawn_active().await;
    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();
    let user_id = uuid::Uuid::now_v7().to_string();

    let mut body = plan_body(tid, vec![]);
    body["user_ids"] = serde_json::json!([user_id]);
    let response = app.post_json("/api/v1/plans", &body).await;
    assert_eq!(response.status().as_u16(), 201);
    let plan: serde_json::Value = response.json().await.unwrap();
    assert_eq!(plan["user_ids"], serde_json::json!([user_id]));

    let list: serde_json::Value = app
        .get("/api/v1/plans?module=test_module")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(list["data"][0]["user_ids"], serde_json::json!([user_id]));

    let other_user = uuid::Uuid::now_v7().to_string();
    let update = serde_json::json!({
        "date": "2026-05-01T08:00:00Z",
        "description": "Tour Innenstadt",
        "status": "planned",
        "transporter_id": tid,
        "stops": [],
        "user_ids": [other_user],
        "cancellation_note": ""
    });
    let plan_id = plan["id"].as_str().unwrap();
    let updated: serde_json::Value = app
        .put_json(&format!("/api/v1/plans/{plan_id}"), &update)
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(updated["user_ids"], serde_json::json!([other_user]));
}

#[tokio::test]
async fn list_plans_filters_by_status() {
    let app = spawn_active().await;
    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();

    let planned: serde_json::Value = app
        .post_json("/api/v1/plans", &plan_body(tid, vec![]))
        .await
        .json()
        .await
        .unwrap();
    let active: serde_json::Value = app
        .post_json("/api/v1/plans", &plan_body(tid, vec![]))
        .await
        .json()
        .await
        .unwrap();

    let start = serde_json::json!({
        "date": "2026-05-01T08:00:00Z",
        "description": "Tour Innenstadt",
        "status": "active",
        "transporter_id": tid,
        "stops": [],
        "user_ids": [],
        "cancellation_note": ""
    });
    let active_id = active["id"].as_str().unwrap();
    let resp = app
        .put_json(&format!("/api/v1/plans/{active_id}"), &start)
        .await;
    assert_eq!(resp.status().as_u16(), 200);

    let only_active: serde_json::Value = app
        .get("/api/v1/plans?module=test_module&status=active")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(only_active["data"].as_array().unwrap().len(), 1);
    assert_eq!(only_active["data"][0]["id"], active["id"]);

    let both: serde_json::Value = app
        .get("/api/v1/plans?module=test_module&status=active&status=planned")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(both["data"].as_array().unwrap().len(), 2);

    let unfiltered: serde_json::Value = app
        .get("/api/v1/plans?module=test_module")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(unfiltered["data"].as_array().unwrap().len(), 2);
    let planned_id = planned["id"].as_str().unwrap();
    let unfiltered_ids: Vec<&str> = unfiltered["data"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|p| p["id"].as_str())
        .collect();
    assert!(
        unfiltered_ids.contains(&planned_id),
        "unfiltered list must include the planned plan, got: {unfiltered_ids:?}"
    );
}

#[tokio::test]
async fn list_plans_returns_correct_user_ids_and_stops_under_multiple_joins() {
    // Guards the ARRAY_AGG(DISTINCT ...) aggregation under three LEFT JOINs: a plan with
    // 2 users and 2 stops must not fan out rows and duplicate or lose entries.
    let app = spawn_active().await;
    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();

    let stop1 = create_stop(&app).await;
    let cid1 = stop1.as_str().unwrap();
    let stop2 = create_stop(&app).await;
    let cid2 = stop2.as_str().unwrap();

    let user1 = uuid::Uuid::now_v7().to_string();
    let user2 = uuid::Uuid::now_v7().to_string();

    let mut body = plan_body(tid, vec![cid1, cid2]);
    body["user_ids"] = serde_json::json!([user1, user2]);
    let resp = app.post_json("/api/v1/plans", &body).await;
    assert_eq!(resp.status().as_u16(), 201);

    let list: serde_json::Value = app
        .get("/api/v1/plans?module=test_module&status=planned")
        .await
        .json()
        .await
        .unwrap();

    let plan = &list["data"][0];
    let mut got_users: Vec<&str> = plan["user_ids"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v.as_str())
        .collect();
    got_users.sort_unstable();

    let mut expected_users = vec![user1.as_str(), user2.as_str()];
    expected_users.sort_unstable();

    assert_eq!(
        got_users, expected_users,
        "user_ids must contain exactly 2 distinct entries"
    );
    assert_eq!(
        plan["stops"].as_array().unwrap().len(),
        2,
        "stops must contain exactly 2 entries"
    );
}

#[tokio::test]
async fn create_plan_with_invalid_user_id_returns_400() {
    let app = spawn_active().await;
    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();

    let mut body = plan_body(tid, vec![]);
    body["user_ids"] = serde_json::json!(["kein-uuid"]);
    let response = app.post_json("/api/v1/plans", &body).await;
    assert_eq!(response.status().as_u16(), 400);
}

#[tokio::test]
async fn revert_started_plan_returns_to_planned() {
    let app = spawn_active().await;
    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();

    let plan: serde_json::Value = app
        .post_json("/api/v1/plans", &plan_body(tid, vec![]))
        .await
        .json()
        .await
        .unwrap();
    let plan_id = plan["id"].as_str().unwrap();

    let mut update = serde_json::json!({
        "date": "2026-05-01T08:00:00Z",
        "description": "Tour Innenstadt",
        "status": "active",
        "transporter_id": tid,
        "stops": [],
        "user_ids": [],
        "cancellation_note": ""
    });
    let resp = app
        .put_json(&format!("/api/v1/plans/{plan_id}"), &update)
        .await;
    assert_eq!(resp.status().as_u16(), 200);

    update["status"] = serde_json::json!("planned");
    let reverted: serde_json::Value = app
        .put_json(&format!("/api/v1/plans/{plan_id}"), &update)
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(reverted["status"], "planned");

    update["status"] = serde_json::json!("active");
    let restarted: serde_json::Value = app
        .put_json(&format!("/api/v1/plans/{plan_id}"), &update)
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(restarted["status"], "active");
}

#[tokio::test]
async fn route_geometry_round_trips_through_repository() {
    use domain::operation_plan::{OperationPlanReader, OperationPlanWriter, RouteMetrics};
    use domain::shared::{coordinates::Coordinate, distance::Distance};
    use server::infra::pg_operation_plan::PgOperationPlanRepository;

    let app = spawn_active().await;
    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();
    let resp = app
        .post_json("/api/v1/plans", &plan_body(tid, vec![]))
        .await;
    let plan_json: serde_json::Value = resp.json().await.unwrap();
    let plan_id: uuid::Uuid = plan_json["id"].as_str().unwrap().parse().unwrap();

    let repo = PgOperationPlanRepository::new(app.db_pool.clone());
    let mut plan = repo.by_id(domain::Id::new(plan_id)).await.unwrap();
    let geometry = vec![
        Coordinate::new(54.76, 9.43).unwrap(),
        Coordinate::new(54.80, 9.44).unwrap(),
    ];
    plan.set_metrics(RouteMetrics {
        distance: Some(Distance::new(1234.0).unwrap()),
        total_demand: Some(160.0),
        refill_count: 1,
        duration: std::time::Duration::from_secs(900),
        route_geometry: Some(geometry.clone()),
        ..RouteMetrics::default()
    });
    plan.start_point_name = Some("Depot Nord".to_string());
    repo.save(&plan).await.unwrap();

    let reloaded = repo.by_id(domain::Id::new(plan_id)).await.unwrap();
    assert_eq!(reloaded.route_geometry(), Some(geometry.as_slice()));
    assert_eq!(reloaded.distance.map(|d| d.meters()), Some(1234.0));
    assert_eq!(reloaded.start_point_name.as_deref(), Some("Depot Nord"));
}

async fn mock_streamlet_ok() -> wiremock::MockServer {
    testkit::mock_streamlet(
        wiremock::ResponseTemplate::new(200).set_body_json(testkit::streamlet_ok_without_refill()),
    )
    .await
}

fn demand_plan_body(
    transporter_id: &str,
    stop_ids: Vec<&str>,
    org: uuid::Uuid,
) -> serde_json::Value {
    serde_json::json!({
        "module": "test_module",
        "date": "2026-05-01T08:00:00Z",
        "description": "Sammlung",
        "transporter_id": transporter_id,
        "stops": stop_ids,
        "user_ids": [],
        "organization_id": org.to_string(),
    })
}

#[tokio::test]
async fn plan_uses_transporter_capacity_by_default() {
    let app = spawn_active().await;
    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();

    let response = app
        .post_json("/api/v1/plans", &plan_body(tid, vec![]))
        .await;

    assert_eq!(response.status().as_u16(), 201);
    let plan: serde_json::Value = response.json().await.unwrap();
    assert_eq!(plan["transporter_capacity_used"], true);
}

#[tokio::test]
async fn plan_with_trailer_may_skip_transporter_capacity() {
    let app = spawn_active().await;
    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();
    let trailer = create_trailer(&app).await;

    let mut body = plan_body(tid, vec![]);
    body["trailer_id"] = trailer["id"].clone();
    body["transporter_capacity_used"] = serde_json::json!(false);
    let response = app.post_json("/api/v1/plans", &body).await;
    assert_eq!(response.status().as_u16(), 201);
    let created: serde_json::Value = response.json().await.unwrap();
    let id = created["id"].as_str().unwrap();

    let got: serde_json::Value = app
        .get(&format!("/api/v1/plans/{id}"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(got["transporter_capacity_used"], false);

    let list: serde_json::Value = app
        .get("/api/v1/plans?module=test_module")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(list["data"][0]["transporter_capacity_used"], false);
}

#[tokio::test]
async fn plan_without_trailer_must_use_transporter_capacity() {
    let app = spawn_active().await;
    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();

    let mut body = plan_body(tid, vec![]);
    body["transporter_capacity_used"] = serde_json::json!(false);
    let response = app.post_json("/api/v1/plans", &body).await;

    assert_eq!(response.status().as_u16(), 400);
    let error: serde_json::Value = response.json().await.unwrap();
    assert_eq!(error["code"], "plan.transporter_capacity_required");
}

#[tokio::test]
async fn update_plan_switches_transporter_capacity_off_with_trailer_only() {
    let app = spawn_active().await;
    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();
    let trailer = create_trailer(&app).await;
    let created: serde_json::Value = app
        .post_json("/api/v1/plans", &plan_body(tid, vec![]))
        .await
        .json()
        .await
        .unwrap();
    let id = created["id"].as_str().unwrap();
    let update = |trailer_id: serde_json::Value| {
        serde_json::json!({
            "date": "2026-05-01T08:00:00Z",
            "description": "Nur Anhaenger",
            "status": "planned",
            "transporter_id": tid,
            "trailer_id": trailer_id,
            "transporter_capacity_used": false,
            "stops": [],
            "user_ids": [],
            "cancellation_note": ""
        })
    };

    let rejected = app
        .put_json(
            &format!("/api/v1/plans/{id}"),
            &update(serde_json::Value::Null),
        )
        .await;
    assert_eq!(rejected.status().as_u16(), 400);

    let accepted = app
        .put_json(
            &format!("/api/v1/plans/{id}"),
            &update(trailer["id"].clone()),
        )
        .await;
    assert_eq!(accepted.status().as_u16(), 200);
    let plan: serde_json::Value = accepted.json().await.unwrap();
    assert_eq!(plan["transporter_capacity_used"], false);
}

/// Transporter 5000 + trailer 3000; with the transporter's capacity left out
/// the solver must only be offered the trailer's 3000.
#[tokio::test]
async fn route_capacity_leaves_out_unused_transporter_capacity() {
    let streamlet = mock_streamlet_ok().await;
    let app = spawn_active_with_routing(&streamlet.uri()).await;
    let org = child_org(&app, "Sammlung Nord", ROOT_ORG_ID).await;
    let stop = create_thing(&app, org, "Stopp").await.to_string();
    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();
    let trailer = create_trailer(&app).await;

    let mut body = demand_plan_body(tid, vec![&stop], org);
    body["trailer_id"] = trailer["id"].clone();
    body["transporter_capacity_used"] = serde_json::json!(false);
    let response = app.post_json("/api/v1/plans", &body).await;
    assert_eq!(response.status().as_u16(), 201);

    let requests = streamlet.received_requests().await.unwrap();
    let solve: serde_json::Value = requests.last().unwrap().body_json().unwrap();
    assert_eq!(solve["problem"]["vehicles"][0]["tank"]["capacity"], 3000.0);
}

#[tokio::test]
async fn list_plans_filters_by_date() {
    let app = spawn_active().await;
    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();

    let mut ids = Vec::new();
    for date in [
        "2026-12-03T23:30:00Z",
        "2026-12-04T08:00:00Z",
        "2026-12-05T00:00:00Z",
    ] {
        let mut body = plan_body(tid, vec![]);
        body["date"] = serde_json::json!(date);
        let created: serde_json::Value = app
            .post_json("/api/v1/plans", &body)
            .await
            .json()
            .await
            .unwrap();
        ids.push(created["id"].clone());
    }

    let on_the_fourth: serde_json::Value = app
        .get("/api/v1/plans?module=test_module&date=2026-12-04")
        .await
        .json()
        .await
        .unwrap();
    let data = on_the_fourth["data"].as_array().unwrap();
    assert_eq!(data.len(), 1);
    assert_eq!(data[0]["id"], ids[1]);

    let all: serde_json::Value = app
        .get("/api/v1/plans?module=test_module")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(all["data"].as_array().unwrap().len(), 3);
}
