use crate::helpers::spawn_app_with_routing;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn encoded_line() -> String {
    let line = geo_types::LineString::from(vec![(9.4347, 54.7687), (9.4358, 54.7922)]);
    polyline::encode_coordinates(line, 6).unwrap()
}

fn streamlet_ok() -> serde_json::Value {
    serde_json::json!({
        "routes": [{
            "vehicle": 1,
            "stops": [
                {"VehicleStart": 1}, {"Refill": 1}, {"Customer": 1}, {"Depot": 1}
            ],
            "distance": 12500.0,
            "travel_time": 3600.0,
            "wait_time": 0.0,
            "geometry": {"format": "polyline", "value": encoded_line()}
        }],
        "unserved": [],
        "total_distance": 12500.0,
        "total_travel_time": 3600.0
    })
}

async fn mock_streamlet(response: ResponseTemplate) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/solve"))
        .respond_with(response)
        .mount(&server)
        .await;
    server
}

async fn create_transporter(app: &testkit::TestApp) -> serde_json::Value {
    let body = serde_json::json!({
        "number_plate": format!("FL RT {}", &uuid::Uuid::now_v7().simple().to_string()[..4]),
        "description": "Routing-Transporter",
        "capacities": { "water": 2000.0 },
        "model": "Unimog",
        "availability": "available",
        "type": "transporter",
        "driving_license": "BE",
        "height": 2.1, "width": 2.0, "length": 5.0, "weight": 3500.0
    });
    let resp = app.post_json("/api/v1/vehicles", &body).await;
    assert_eq!(resp.status().as_u16(), 201, "vehicle setup failed");
    resp.json().await.unwrap()
}

/// A cluster only gets coordinates (centroid) when it contains trees.
async fn create_cluster_with_tree(app: &testkit::TestApp) -> String {
    create_named_cluster_with_tree(app, "Routing-Cluster").await
}

async fn create_named_cluster_with_tree(app: &testkit::TestApp, name: &str) -> String {
    let tree_id = uuid::Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO trees (id, planting_year, species, number, latitude, longitude, geometry, description, organization_id)
        VALUES ($1, 2020, 'Eiche', 'RT-001', 54.79, 9.44, ST_SetSRID(ST_MakePoint(9.44, 54.79), 4326), 'Routing', '01980000-0000-7000-8000-000000000001')"#,
    )
    .bind(tree_id)
    .execute(&app.db_pool)
    .await
    .unwrap();
    let body = serde_json::json!({
        "name": name,
        "address": "Testweg 1",
        "description": "Routing",
        "soil_condition": "Su3",
        "tree_ids": [tree_id]
    });
    let resp = app.post_json("/api/v1/clusters", &body).await;
    assert_eq!(resp.status().as_u16(), 201, "cluster setup failed");
    let cluster: serde_json::Value = resp.json().await.unwrap();
    cluster["id"].as_str().unwrap().to_string()
}

fn plan_body(transporter_id: &str, cluster_id: &str) -> serde_json::Value {
    serde_json::json!({
        "date": "2026-08-15T06:00:00+00:00",
        "description": "Routing-Plan",
        "transporter_id": transporter_id,
        "module": "irrigation",
        "stops": [cluster_id],
        "user_ids": []
    })
}

/// No organization sets a water demand, so the route plans the instance default.
#[tokio::test]
async fn route_demand_uses_the_instance_water_demand() {
    let streamlet = mock_streamlet(ResponseTemplate::new(200).set_body_json(streamlet_ok())).await;
    let app = spawn_app_with_routing(&streamlet.uri()).await;
    let transporter = create_transporter(&app).await;
    let tid = transporter["id"].as_str().unwrap();
    let cid = create_cluster_with_tree(&app).await;

    let resp = app.post_json("/api/v1/plans", &plan_body(tid, &cid)).await;
    assert_eq!(resp.status().as_u16(), 201);
    let plan: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(plan["distance"], 12500.0, "the route was computed");
    assert_eq!(plan["total_demand"], 80.0); // 1 tree × 80 l
}

#[tokio::test]
async fn itinerary_labels_stops_with_the_cluster_name() {
    let streamlet = mock_streamlet(ResponseTemplate::new(200).set_body_json(streamlet_ok())).await;
    let app = spawn_app_with_routing(&streamlet.uri()).await;
    let transporter = create_transporter(&app).await;
    let cluster = create_named_cluster_with_tree(&app, "Cluster Nord").await;
    let resp = app
        .post_json(
            "/api/v1/plans",
            &plan_body(transporter["id"].as_str().unwrap(), &cluster),
        )
        .await;
    assert_eq!(resp.status().as_u16(), 201);
    let plan: serde_json::Value = resp.json().await.unwrap();

    let resp = app
        .get(&format!(
            "/api/v1/plans/{}/itinerary",
            plan["id"].as_str().unwrap()
        ))
        .await;

    assert_eq!(resp.status().as_u16(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["module"], "irrigation");
    assert_eq!(body["capacity_kind"], "water");
    assert_eq!(body["capacity_unit"], "l");
    let stop = body["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["kind"] == "stop")
        .unwrap();
    assert_eq!(stop["stop"], cluster.as_str());
    assert_eq!(stop["name"], "Cluster Nord");
    assert_eq!(stop["demand"], 80.0);
}
