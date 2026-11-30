use crate::helpers::{self, spawn_app};
use testkit::ROOT_ORG_ID;
use testkit::{child_org, create_vehicle_with};

async fn create_transporter(app: &testkit::TestApp) -> serde_json::Value {
    let body = serde_json::json!({
        "number_plate": "FL-GE 100",
        "description": "Giesswagen",
        "capacities": { "water": 5000.0 },
        "model": "MAN TGS",
        "availability": "available",
        "type": "transporter",
        "driving_license": "C",
        "height": 3.2, "width": 2.5, "length": 8.0, "weight": 12000.0
    });
    let resp = app.post_json("/api/v1/vehicles", &body).await;
    resp.json().await.unwrap()
}

#[tokio::test]
async fn a_transporter_without_the_plan_kind_is_refused() {
    let app = spawn_app().await;
    let cluster = create_cluster(&app).await;
    let cluster = cluster["id"].as_str().unwrap();
    let transporter = create_vehicle_with(&app, serde_json::json!({})).await;
    let res = app
        .post_json(
            "/api/v1/plans",
            &serde_json::json!({
                "module": "irrigation",
                "date": "2026-11-02T08:00:00Z",
                "description": "",
                "transporter_id": transporter,
                "stops": [cluster],
                "user_ids": [],
                "transporter_capacity_used": true
            }),
        )
        .await;
    assert_eq!(res.status(), 422);
    assert_eq!(
        res.json::<serde_json::Value>().await.unwrap()["code"],
        "vehicle.capacity_missing"
    );
}

async fn create_cluster(app: &testkit::TestApp) -> serde_json::Value {
    let body = serde_json::json!({
        "name": "Testcluster",
        "address": "Testweg 1",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": []
    });
    let resp = app.post_json("/api/v1/clusters", &body).await;
    resp.json().await.unwrap()
}

async fn create_tree_in_cluster(
    app: &testkit::TestApp,
    number: &str,
    cluster_id: &str,
) -> serde_json::Value {
    let body = serde_json::json!({
        "species": "Eiche",
        "number": number,
        "planting_year": 2020,
        "latitude": 54.79,
        "longitude": 9.43,
        "description": "Testbaum",
        "tree_cluster_id": cluster_id
    });
    let resp = app.post_json("/api/v1/trees", &body).await;
    assert_eq!(resp.status().as_u16(), 201);
    resp.json().await.unwrap()
}

fn plan_body(transporter_id: &str, cluster_ids: Vec<&str>) -> serde_json::Value {
    serde_json::json!({
        "module": "irrigation",
        "date": "2026-05-01T08:00:00Z",
        "description": "Bewaesserung Innenstadt",
        "transporter_id": transporter_id,
        "stops": cluster_ids,
        "user_ids": []
    })
}

fn update_body_with_status(
    transporter_id: &str,
    cluster_ids: Vec<&str>,
    status: &str,
    cancellation_note: &str,
    outcomes: serde_json::Value,
) -> serde_json::Value {
    serde_json::json!({
        "date": "2026-05-01T08:00:00Z",
        "description": "Bewaesserung Innenstadt",
        "status": status,
        "transporter_id": transporter_id,
        "stops": cluster_ids,
        "user_ids": [],
        "cancellation_note": cancellation_note,
        "outcomes": outcomes,
    })
}

#[tokio::test]
async fn finish_plan_marks_just_watered_and_persists_outcomes() {
    let app = spawn_app().await;

    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();

    let cluster = create_cluster(&app).await;
    let cid = cluster["id"].as_str().unwrap();
    assert!(
        cluster["last_watered"].is_null(),
        "cluster should start without last_watered"
    );
    let tree = create_tree_in_cluster(&app, "T-JW-001", cid).await;
    let tree_id = tree["id"].as_str().unwrap();

    let create_resp = app
        .post_json("/api/v1/plans", &plan_body(tid, vec![cid]))
        .await;
    let plan: serde_json::Value = create_resp.json().await.unwrap();
    let plan_id = plan["id"].as_str().unwrap();

    let activate = update_body_with_status(tid, vec![cid], "active", "", serde_json::json!([]));
    let activate_resp = app
        .put_json(&format!("/api/v1/plans/{}", plan_id), &activate)
        .await;
    assert_eq!(activate_resp.status().as_u16(), 200);

    let cluster_active: serde_json::Value = app
        .get(&format!("/api/v1/clusters/{}", cid))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(
        cluster_active["watering_status"], "unknown",
        "starting a plan must not change the watering status"
    );

    let finish = update_body_with_status(
        tid,
        vec![cid],
        "finished",
        "",
        serde_json::json!([{
            "stop": cid,
            "completed": true,
            "amount": 1234.5
        }]),
    );
    let finish_resp = app
        .put_json(&format!("/api/v1/plans/{}", plan_id), &finish)
        .await;
    assert_eq!(finish_resp.status().as_u16(), 200);

    let finished: serde_json::Value = finish_resp.json().await.unwrap();
    assert_eq!(finished["status"], "finished");
    let outcomes = finished["outcomes"].as_array().unwrap();
    assert_eq!(outcomes.len(), 1);
    assert_eq!(outcomes[0]["stop"], cid);
    assert_eq!(outcomes[0]["completed"], true);
    assert_eq!(outcomes[0]["amount"], 1234.5);

    let cluster_after = app.get(&format!("/api/v1/clusters/{}", cid)).await;
    let cluster_after: serde_json::Value = cluster_after.json().await.unwrap();
    assert!(
        cluster_after["last_watered"].is_string(),
        "cluster.last_watered must be set after plan finish, got {:?}",
        cluster_after["last_watered"]
    );
    assert_eq!(
        cluster_after["watering_status"], "just_watered",
        "cluster must be flagged just watered after plan finish"
    );

    let tree_after: serde_json::Value = app
        .get(&format!("/api/v1/trees/{}", tree_id))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(
        tree_after["watering_status"], "just_watered",
        "trees of a watered cluster must be flagged just watered"
    );
    assert!(
        tree_after["last_watered"].is_string(),
        "tree.last_watered must be set after plan finish, got {:?}",
        tree_after["last_watered"]
    );
}

#[tokio::test]
async fn just_watered_expires_back_to_sensor_derived_status() {
    let app = spawn_app().await;

    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();
    let cluster = create_cluster(&app).await;
    let cid = cluster["id"].as_str().unwrap();
    let tree = create_tree_in_cluster(&app, "T-JW-002", cid).await;
    let tree_id = tree["id"].as_str().unwrap();

    finish_plan_for_cluster(&app, tid, cid).await;

    let root_org = domain::Id::new(ROOT_ORG_ID);

    let clusters = helpers::irrigation_cluster_service(&app);
    let fresh = clusters
        .expire_just_watered(root_org, chrono::Utc::now() - chrono::Duration::hours(24))
        .await
        .expect("expiry sweep must succeed");
    assert_eq!(fresh, 0, "a cluster watered just now must not expire yet");

    let expired = clusters
        .expire_just_watered(root_org, chrono::Utc::now() + chrono::Duration::hours(1))
        .await
        .expect("expiry sweep must succeed");
    assert_eq!(expired, 1);

    let cluster_after: serde_json::Value = app
        .get(&format!("/api/v1/clusters/{}", cid))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(
        cluster_after["watering_status"], "unknown",
        "a cluster without sensor-backed trees falls back to unknown"
    );
    assert!(
        cluster_after["last_watered"].is_string(),
        "expiry must keep last_watered"
    );

    let tree_after: serde_json::Value = app
        .get(&format!("/api/v1/trees/{}", tree_id))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(tree_after["watering_status"], "unknown");
    assert!(
        tree_after["last_watered"].is_string(),
        "expiry must keep last_watered"
    );
}

async fn finish_plan_for_cluster(app: &testkit::TestApp, transporter_id: &str, cluster_id: &str) {
    let create_resp = app
        .post_json(
            "/api/v1/plans",
            &plan_body(transporter_id, vec![cluster_id]),
        )
        .await;
    let plan: serde_json::Value = create_resp.json().await.unwrap();
    let plan_id = plan["id"].as_str().unwrap();

    let activate = app
        .put_json(
            &format!("/api/v1/plans/{}", plan_id),
            &update_body_with_status(
                transporter_id,
                vec![cluster_id],
                "active",
                "",
                serde_json::json!([]),
            ),
        )
        .await;
    assert_eq!(activate.status().as_u16(), 200);

    let finish = app
        .put_json(
            &format!("/api/v1/plans/{}", plan_id),
            &update_body_with_status(
                transporter_id,
                vec![cluster_id],
                "finished",
                "",
                serde_json::json!([{
                    "stop": cluster_id,
                    "completed": true,
                    "amount": 500.0
                }]),
            ),
        )
        .await;
    assert_eq!(finish.status().as_u16(), 200);
}

fn demand_encoded_line() -> String {
    let line = geo_types::LineString::from(vec![(9.4347, 54.7687), (9.4358, 54.7922)]);
    polyline::encode_coordinates(line, 6).unwrap()
}

fn demand_streamlet_ok() -> serde_json::Value {
    serde_json::json!({
        "routes": [{
            "vehicle": 1,
            "stops": [
                {"VehicleStart": 1}, {"Customer": 1}, {"Depot": 1}
            ],
            "distance": 1000.0,
            "travel_time": 600.0,
            "wait_time": 0.0,
            "geometry": {"format": "polyline", "value": demand_encoded_line()}
        }],
        "unserved": [],
        "total_distance": 1000.0,
        "total_travel_time": 600.0
    })
}

async fn mock_streamlet_ok() -> wiremock::MockServer {
    let server = wiremock::MockServer::start().await;
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .and(wiremock::matchers::path("/v1/solve"))
        .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(demand_streamlet_ok()))
        .mount(&server)
        .await;
    server
}

/// Inserts `tree_count` trees for `org` at `(lat, lon)` and wraps them in a
/// new cluster, giving route computation a stop with a known tree count.
async fn create_cluster_with_trees_in_org(
    app: &testkit::TestApp,
    org: uuid::Uuid,
    tree_count: usize,
    lat: f64,
    lon: f64,
) -> String {
    let mut tree_ids = Vec::new();
    for i in 0..tree_count {
        let tree_id = uuid::Uuid::now_v7();
        sqlx::query(
            r#"INSERT INTO trees (id, planting_year, species, number, latitude, longitude, geometry, description, organization_id)
            VALUES ($1, 2020, 'Eiche', $2, $3, $4, ST_SetSRID(ST_MakePoint($4, $3), 4326), 'Demand-Test', $5)"#,
        )
        .bind(tree_id)
        .bind(format!("DT-{i}"))
        .bind(lat)
        .bind(lon)
        .bind(org)
        .execute(&app.db_pool)
        .await
        .unwrap();
        tree_ids.push(tree_id.to_string());
    }
    let body = serde_json::json!({
        "name": "Demand-Cluster",
        "address": "Testweg 1",
        "description": "Demand",
        "soil_condition": "Su3",
        "tree_ids": tree_ids,
        "organization_id": org.to_string(),
    });
    let resp = app.post_json("/api/v1/clusters", &body).await;
    assert_eq!(resp.status().as_u16(), 201, "cluster setup failed");
    let cluster: serde_json::Value = resp.json().await.unwrap();
    cluster["id"].as_str().unwrap().to_string()
}

fn demand_plan_body(
    transporter_id: &str,
    cluster_ids: Vec<&str>,
    org: uuid::Uuid,
) -> serde_json::Value {
    serde_json::json!({
        "module": "irrigation",
        "date": "2026-05-01T08:00:00Z",
        "description": "Bewaesserung",
        "transporter_id": transporter_id,
        "stops": cluster_ids,
        "user_ids": [],
        "organization_id": org.to_string(),
    })
}

/// Two sibling organizations set different water demands; each plan must use
/// its own organization's value, not the YAML instance default.
#[tokio::test]
async fn two_organizations_plan_with_their_own_water_demand() {
    let streamlet = mock_streamlet_ok().await;
    let app = helpers::spawn_app_with_routing(&streamlet.uri()).await;

    let root = ROOT_ORG_ID;
    let org_a = child_org(&app, "Bewaesserung Nord", root).await;
    let org_b = child_org(&app, "Bewaesserung Sued", root).await;
    for (org, liters) in [(org_a, 50.0), (org_b, 200.0)] {
        let resp = app
            .put_json(
                &format!("/api/v1/organizations/{org}/settings/irrigation"),
                &serde_json::json!({ "water_demand": liters }),
            )
            .await;
        assert_eq!(resp.status().as_u16(), 200);
    }

    let cluster_a = create_cluster_with_trees_in_org(&app, org_a, 3, 54.79, 9.43).await;
    let cluster_b = create_cluster_with_trees_in_org(&app, org_b, 3, 54.80, 9.45).await;

    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();

    let resp_a = app
        .post_json(
            "/api/v1/plans",
            &demand_plan_body(tid, vec![&cluster_a], org_a),
        )
        .await;
    assert_eq!(resp_a.status().as_u16(), 201);
    let plan_a: serde_json::Value = resp_a.json().await.unwrap();

    let resp_b = app
        .post_json(
            "/api/v1/plans",
            &demand_plan_body(tid, vec![&cluster_b], org_b),
        )
        .await;
    assert_eq!(resp_b.status().as_u16(), 201);
    let plan_b: serde_json::Value = resp_b.json().await.unwrap();

    assert_eq!(plan_a["total_demand"], 150.0, "3 trees x 50 l");
    assert_eq!(plan_b["total_demand"], 600.0, "3 trees x 200 l");
}
