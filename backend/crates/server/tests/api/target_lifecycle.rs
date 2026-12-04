use domain::{
    comment::{CommentBody, CommentDraft, CommentReader, CommentSubject, CommentWriter},
    shared::pagination::Pagination,
    target::TargetRef,
};
use server::{
    infra::pg_comment::PgCommentRepository, service::target_lifecycle::TargetLifecycleService,
};
use testkit::{
    ROOT_ORG_ID, TestApp,
    test_module::{KEY, THING_KIND},
};
use uuid::Uuid;

use crate::helpers::{
    attach_sensor_to_thing, insert_sensor_with_model, insert_thing, level_model_id, spawn_active,
};

fn lifecycle(app: &TestApp) -> TargetLifecycleService {
    TargetLifecycleService::new(
        app.state.sensor_service.clone(),
        app.state.comment_service.clone(),
    )
}

fn target_of(thing: Uuid) -> TargetRef {
    TargetRef::new(KEY, THING_KIND, thing).unwrap()
}

async fn comment_on(repo: &PgCommentRepository, target: &TargetRef, body: &str) {
    repo.save_new(CommentDraft {
        subject: CommentSubject::Target(target.clone()),
        author_id: Uuid::now_v7(),
        body: CommentBody::new(body).unwrap(),
    })
    .await
    .unwrap();
}

async fn comment_total(repo: &PgCommentRepository, target: &TargetRef) -> u64 {
    repo.list_for_subject(
        CommentSubject::Target(target.clone()),
        Pagination::new(1, 25),
    )
    .await
    .unwrap()
    .total
}

async fn sensor_json(app: &TestApp, id: &str) -> serde_json::Value {
    app.get(&format!("/api/v1/sensors/{id}"))
        .await
        .json()
        .await
        .unwrap()
}

#[tokio::test]
async fn deleted_frees_the_sensor_and_deletes_the_comments() {
    let app = spawn_active().await;
    let comments = PgCommentRepository::new(app.db_pool.clone());
    let doomed = insert_thing(&app, ROOT_ORG_ID, "Verschwindet").await;
    let kept = insert_thing(&app, ROOT_ORG_ID, "Bleibt").await;
    let sensor_id = "eui-lifecycle-deleted";
    insert_sensor_with_model(&app, sensor_id, level_model_id(&app).await, true).await;
    attach_sensor_to_thing(&app, sensor_id, doomed).await;
    comment_on(&comments, &target_of(doomed), "erster").await;
    comment_on(&comments, &target_of(doomed), "zweiter").await;
    comment_on(&comments, &target_of(kept), "bleibt").await;

    lifecycle(&app)
        .deleted(&target_of(doomed))
        .await
        .expect("the core cleans up after a deleted target");

    let sensor = sensor_json(&app, sensor_id).await;
    assert!(sensor["target"].is_null(), "sensor is freed: {sensor}");
    let still_activated: bool =
        sqlx::query_scalar("SELECT activated_at IS NOT NULL FROM sensors WHERE id = $1")
            .bind(sensor_id)
            .fetch_one(&app.db_pool)
            .await
            .unwrap();
    assert!(still_activated, "sensor stays activated");
    assert_eq!(comment_total(&comments, &target_of(doomed)).await, 0);
    assert_eq!(comment_total(&comments, &target_of(kept)).await, 1);
}

#[tokio::test]
async fn deleted_without_sensor_or_comments_is_a_no_op() {
    let app = spawn_active().await;
    let comments = PgCommentRepository::new(app.db_pool.clone());
    let bare = insert_thing(&app, ROOT_ORG_ID, "Ohne alles").await;
    let other = insert_thing(&app, ROOT_ORG_ID, "Daneben").await;
    let sensor_id = "eui-lifecycle-bystander";
    insert_sensor_with_model(&app, sensor_id, level_model_id(&app).await, true).await;
    attach_sensor_to_thing(&app, sensor_id, other).await;
    comment_on(&comments, &target_of(other), "bleibt").await;

    lifecycle(&app)
        .deleted(&target_of(bare))
        .await
        .expect("nothing to clean up is no error");

    let sensor = sensor_json(&app, sensor_id).await;
    assert_eq!(sensor["target"]["id"], other.to_string());
    assert_eq!(comment_total(&comments, &target_of(other)).await, 1);
}
