use std::sync::Arc;

use bins_domain::{
    bin::{Bin, BinReader},
    port::BinDirectory,
    values::BinDepth,
};
use bins_server::infra::pg_bin::PgBinRepository;
use chrono::{DateTime, TimeZone, Utc};
use domain::{
    Id, RepositoryError,
    events::{DomainEvent, SensorDataReceivedPayload},
    module::ModuleKey,
    planning::{StopOutcome, StopRef},
    sensor::{SensorId, data::Measurement},
    sensor_model::{AbilityKey, SensorAbilityUnit},
};
use serde_json::json;
use server::service::event_bus::EventHandler;
use uuid::Uuid;
use waste_domain::bin_state::{BinState, BinStateReader, BinStateWriter};
use waste_server::{
    handlers::{emptied::BinsEmptied, fill_level::FillLevelFromSensor},
    infra::pg_bin_state::PgBinStateRepository,
};

use crate::helpers::{bin_body, create_bin, id_of, state, waste_app};
use testkit::{ROOT_ORG_ID, TestApp, child_org, set_module};

/// Hands out the bin as it was before a concurrent write, like a handler that
/// loaded it just before an HTTP request saved.
struct StaleBin(Bin);

#[async_trait::async_trait]
impl BinDirectory for StaleBin {
    async fn by_ids(&self, _ids: &[Id<Bin>]) -> Result<Vec<Bin>, RepositoryError> {
        Ok(vec![self.0.clone()])
    }
}

/// Hands out the state as it was before a concurrent write.
struct StaleState(BinState);

#[async_trait::async_trait]
impl BinStateReader for StaleState {
    async fn by_ids(&self, _ids: &[Id<Bin>]) -> Result<Vec<BinState>, RepositoryError> {
        Ok(vec![self.0.clone()])
    }
}

async fn organization_of(app: &TestApp, bin: Uuid) -> Uuid {
    sqlx::query_scalar("SELECT organization_id FROM bins WHERE id = $1")
        .bind(bin)
        .fetch_one(&app.db_pool)
        .await
        .unwrap()
}

async fn transfer(app: &TestApp, bin: Uuid, to: Uuid) {
    let res = app
        .patch_json(
            &format!("/api/v1/bins/{bin}/organization"),
            &json!({ "organization_id": to }),
        )
        .await;
    assert_eq!(res.status(), 204, "{}", res.text().await.unwrap());
}

fn reading(bin: Uuid, centimeters: f64) -> DomainEvent {
    DomainEvent::SensorDataReceived(SensorDataReceivedPayload {
        sensor_id: SensorId::new("eui-concurrent").unwrap(),
        target: Some(bins_domain::bin_target(Id::new(bin))),
        readings: vec![Measurement {
            ability: AbilityKey::new("distance").unwrap(),
            depth_cm: 0,
            value: centimeters,
            unit: SensorAbilityUnit::Centimeter,
        }],
    })
}

fn finished(bin: Uuid, at: DateTime<Utc>) -> DomainEvent {
    DomainEvent::OperationPlanFinished {
        plan_id: Id::new_v7(),
        module: ModuleKey::new("waste").unwrap(),
        stops: vec![],
        finished_at: at,
        outcomes: vec![StopOutcome {
            stop: StopRef::new(bin),
            completed: true,
            amount: None,
        }],
    }
}

fn hour(h: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 11, 2, h, 0, 0).unwrap()
}

fn depth() -> BinDepth {
    BinDepth::new(120).unwrap()
}

#[tokio::test]
async fn a_reading_does_not_undo_a_concurrent_transfer() {
    let app = waste_app().await;
    let child = child_org(&app, "Bauhof", ROOT_ORG_ID).await;
    set_module(&app, child, "waste", true, true).await;
    let bin = id_of(&create_bin(&app, "AB-1").await);
    let before_transfer = PgBinRepository::new(app.db_pool.clone())
        .by_id(Id::new(bin))
        .await
        .unwrap();
    let states = Arc::new(PgBinStateRepository::new(app.db_pool.clone()));

    transfer(&app, bin, child).await;
    FillLevelFromSensor::new(Arc::new(StaleBin(before_transfer)), states.clone(), states)
        .handle(&reading(bin, 30.0))
        .await
        .unwrap();

    assert_eq!(organization_of(&app, bin).await, child);
    assert_eq!(state(&app.db_pool, bin).await.fill_fraction, Some(0.75));
}

#[tokio::test]
async fn an_emptying_does_not_undo_a_transfer_or_a_newer_emptying() {
    let app = waste_app().await;
    let child = child_org(&app, "Bauhof", ROOT_ORG_ID).await;
    set_module(&app, child, "waste", true, true).await;
    let bin = id_of(&create_bin(&app, "AB-1").await);
    let states = Arc::new(PgBinStateRepository::new(app.db_pool.clone()));
    let before_emptying = BinState::empty(Id::new(bin));

    BinsEmptied::new(states.clone(), states.clone())
        .handle(&finished(bin, hour(12)))
        .await
        .unwrap();
    transfer(&app, bin, child).await;
    BinsEmptied::new(Arc::new(StaleState(before_emptying)), states)
        .handle(&finished(bin, hour(10)))
        .await
        .unwrap();

    assert_eq!(organization_of(&app, bin).await, child);
    assert_eq!(
        state(&app.db_pool, bin).await.last_emptied_at,
        Some(hour(12))
    );
}

#[tokio::test]
async fn an_older_reading_does_not_overwrite_a_newer_one() {
    let app = waste_app().await;
    let bin = id_of(&create_bin(&app, "AB-1").await);
    let repo = PgBinStateRepository::new(app.db_pool.clone());
    let mut older = BinState::empty(Id::new(bin));
    let mut newer = older.clone();

    assert!(newer.record_fill_level(30.0, depth(), hour(12)));
    repo.save_fill_level(&newer).await.unwrap();
    assert!(older.record_fill_level(108.0, depth(), hour(10)));
    repo.save_fill_level(&older).await.unwrap();

    let state = state(&app.db_pool, bin).await;
    assert_eq!(state.fill_fraction, Some(0.75));
    assert_eq!(state.fill_measured_at, Some(hour(12)));
}

#[tokio::test]
async fn an_older_emptying_does_not_overwrite_a_newer_one() {
    let app = waste_app().await;
    let bin = id_of(&create_bin(&app, "AB-1").await);
    let repo = PgBinStateRepository::new(app.db_pool.clone());
    let mut older = BinState::empty(Id::new(bin));
    let mut newer = older.clone();

    newer.mark_emptied(hour(12));
    repo.save_emptied(&newer).await.unwrap();
    older.mark_emptied(hour(10));
    repo.save_emptied(&older).await.unwrap();

    assert_eq!(
        state(&app.db_pool, bin).await.last_emptied_at,
        Some(hour(12))
    );
}

#[tokio::test]
async fn an_emptying_keeps_the_recorded_reading() {
    let app = waste_app().await;
    let bin = id_of(&create_bin(&app, "AB-1").await);
    let repo = PgBinStateRepository::new(app.db_pool.clone());
    let mut reading = BinState::empty(Id::new(bin));
    assert!(reading.record_fill_level(30.0, depth(), hour(8)));
    repo.save_fill_level(&reading).await.unwrap();

    let mut emptying = BinState::empty(Id::new(bin));
    emptying.mark_emptied(hour(9));
    repo.save_emptied(&emptying).await.unwrap();

    let state = state(&app.db_pool, bin).await;
    assert_eq!(state.fill_fraction, Some(0.75));
    assert_eq!(state.last_emptied_at, Some(hour(9)));
}

#[tokio::test]
async fn an_edit_through_bins_does_not_roll_back_a_reading_or_an_emptying() {
    let app = waste_app().await;
    let bin = id_of(&create_bin(&app, "AB-1").await);
    let repo = PgBinStateRepository::new(app.db_pool.clone());
    let mut fresh = BinState::empty(Id::new(bin));
    assert!(fresh.record_fill_level(30.0, depth(), hour(12)));
    repo.save_fill_level(&fresh).await.unwrap();
    fresh.mark_emptied(hour(11));
    repo.save_emptied(&fresh).await.unwrap();

    let mut edit = bin_body("AB-1");
    edit["latitude"] = json!(54.5);
    edit["depth_cm"] = json!(90);
    let res = app.put_json(&format!("/api/v1/bins/{bin}"), &edit).await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());

    let state = state(&app.db_pool, bin).await;
    assert_eq!(state.fill_fraction, Some(0.75));
    assert_eq!(state.fill_measured_at, Some(hour(12)));
    assert_eq!(state.last_emptied_at, Some(hour(11)));
    let (latitude,): (f64,) = sqlx::query_as("SELECT latitude FROM bins WHERE id = $1")
        .bind(bin)
        .fetch_one(&app.db_pool)
        .await
        .unwrap();
    assert_eq!(latitude, 54.5);
}
