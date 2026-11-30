//! MQTT ingestor: subscribes to a broker topic, looks up the sensor model
//! to pick the wire-format parser a module registered for it, and forwards
//! the normalized reading to [`SensorService::ingest_reading`].
//!
//! Disabled by default; flip `mqtt.enabled = true` (and set `broker_url` /
//! `topic`) to start the background task. The task reconnects automatically
//! through `rumqttc`'s `EventLoop` and survives broker outages.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use rumqttc::{AsyncClient, Event, EventLoop, Incoming, MqttOptions, QoS, Transport};
use secrecy::ExposeSecret;
use serde_json::Value;
use url::Url;

use crate::{
    configuration::MqttSettings,
    service::{
        sensor_parsers::SensorParserRegistry,
        sensor_service::{ReadingIngest, SensorService},
    },
};
use domain::{
    sensor::{SensorId, data::SignalQuality},
    sensor_model::SensorModel,
};

#[derive(Default)]
pub struct MqttHealthState {
    pub connected: AtomicBool,
}

/// Spawns the MQTT subscriber as a tokio task. Returns the health state and,
/// when the subscriber actually started, its `JoinHandle` so the caller can
/// await a clean stop. The task itself logs and recovers from connection
/// errors and exits when `shutdown` signals (or its sender is dropped).
pub fn spawn(
    settings: MqttSettings,
    sensor_service: Arc<SensorService>,
    parsers: Arc<SensorParserRegistry>,
    shutdown: tokio::sync::watch::Receiver<bool>,
) -> Result<(Arc<MqttHealthState>, Option<tokio::task::JoinHandle<()>>), MqttSubscriberError> {
    let state = Arc::new(MqttHealthState::default());

    if !settings.enabled {
        tracing::info!("mqtt subscriber disabled due to config (mqtt.enabled = false)");
        return Ok((state, None));
    }
    if settings.broker_url.is_empty() || settings.topic.is_empty() {
        return Err(MqttSubscriberError::MissingConfig);
    }

    let (client, eventloop) = build_client(&settings)?;
    let topic = settings.topic.clone();
    let task_state = state.clone();

    let handle = tokio::spawn(async move {
        run_event_loop(
            client,
            &topic,
            eventloop,
            sensor_service,
            parsers,
            task_state,
            shutdown,
        )
        .await;
    });

    Ok((state, Some(handle)))
}

fn build_client(settings: &MqttSettings) -> Result<(AsyncClient, EventLoop), MqttSubscriberError> {
    let url = Url::parse(&settings.broker_url).map_err(|e| {
        MqttSubscriberError::InvalidBrokerUrl(format!("{}: {e}", settings.broker_url))
    })?;
    let host = url
        .host_str()
        .ok_or_else(|| MqttSubscriberError::InvalidBrokerUrl("missing host".into()))?
        .to_string();
    let port = url.port().unwrap_or(match url.scheme() {
        "mqtts" | "ssl" => 8883,
        _ => 1883,
    });

    let mut opts = MqttOptions::new(&settings.client_id, host, port);
    opts.set_keep_alive(Duration::from_secs(settings.keep_alive_secs as u64));
    if matches!(url.scheme(), "mqtts" | "ssl") {
        opts.set_transport(Transport::tls_with_default_config());
    }
    if let (Some(user), Some(pwd)) = (&settings.username, &settings.password) {
        opts.set_credentials(user, pwd.expose_secret());
    }

    Ok(AsyncClient::new(opts, 32))
}

async fn run_event_loop(
    client: AsyncClient,
    topic: &str,
    mut eventloop: EventLoop,
    sensor_service: Arc<SensorService>,
    parsers: Arc<SensorParserRegistry>,
    state: Arc<MqttHealthState>,
    mut shutdown: tokio::sync::watch::Receiver<bool>,
) {
    loop {
        let event = tokio::select! {
            // `changed()` also resolves (with Err) when the sender is dropped;
            // both mean the application is going down. An in-flight
            // `handle_publish` below is never interrupted by this.
            _ = shutdown.changed() => {
                tracing::info!("mqtt subscriber shutting down");
                return;
            }
            event = eventloop.poll() => event,
        };
        match event {
            Ok(Event::Incoming(Incoming::ConnAck(_))) => {
                state.connected.store(true, Ordering::Relaxed);
                // Subscriptions are not replayed by the broker across
                // reconnects (clean session), so (re-)subscribe on every
                // ConnAck — including the very first one.
                if let Err(e) = client.subscribe(topic, QoS::AtLeastOnce).await {
                    tracing::error!(error = %e, mqtt.topic = %topic, "mqtt subscribe failed");
                }
            }
            Ok(Event::Incoming(Incoming::Publish(pub_pkt))) => {
                if let Err(e) = handle_publish(&pub_pkt.payload, &sensor_service, &parsers).await {
                    tracing::warn!(error = %e, "mqtt message dropped");
                }
            }
            Ok(Event::Incoming(Incoming::Disconnect)) => {
                state.connected.store(false, Ordering::Relaxed);
            }
            Ok(_) => {}
            Err(e) => {
                state.connected.store(false, Ordering::Relaxed);
                tracing::warn!(error = %e, "mqtt eventloop error; reconnecting");
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
        }
    }
}

async fn handle_publish(
    raw: &[u8],
    sensor_service: &SensorService,
    parsers: &SensorParserRegistry,
) -> Result<(), MqttSubscriberError> {
    let envelope: Value =
        serde_json::from_slice(raw).map_err(|e| MqttSubscriberError::Decode(e.to_string()))?;
    let device = pick_device(&envelope)?;
    let body = unwrap_envelope(&envelope);
    let sensor_id = SensorId::new(device)
        .map_err(|e| MqttSubscriberError::Decode(format!("invalid sensor id: {e}")))?;

    let sensor = sensor_service
        .by_id(&sensor_id)
        .await
        .map_err(|e| MqttSubscriberError::Service(e.to_string()))?;
    let model = sensor_service
        .model_by_id(sensor.model_id())
        .await
        .map_err(|e| MqttSubscriberError::Service(e.to_string()))?;

    let mut ingest = build_ingest(&model, &body, sensor_id, parsers)?;
    if let Some(signal) = extract_signal(&envelope) {
        merge_signal(&mut ingest.raw_payload, signal);
    }
    sensor_service
        .ingest_reading(ingest)
        .await
        .map_err(|e| MqttSubscriberError::Service(e.to_string()))
}

/// Handles both TTN envelopes (`data.uplink_message.decoded_payload` and
/// `uplink_message.decoded_payload`) and a flat body for direct publish tests.
fn unwrap_envelope(v: &Value) -> Value {
    if let Some(decoded) = v
        .pointer("/data/uplink_message/decoded_payload")
        .or_else(|| v.pointer("/uplink_message/decoded_payload"))
    {
        return decoded.clone();
    }
    v.clone()
}

/// Reduces TTN `rx_metadata` (one entry per receiving gateway) to the strongest
/// gateway (highest RSSI). Returns `None` for flat/non-TTN publishes that carry
/// no gateway metadata.
fn extract_signal(envelope: &Value) -> Option<SignalQuality> {
    let rx = envelope
        .pointer("/data/uplink_message/rx_metadata")
        .or_else(|| envelope.pointer("/uplink_message/rx_metadata"))
        .and_then(|v| v.as_array())?;
    let (rssi, gw) = rx
        .iter()
        .filter_map(|gw| gw.get("rssi").and_then(|r| r.as_i64()).map(|r| (r, gw)))
        .max_by_key(|(rssi, _)| *rssi)?;
    let snr = gw.get("snr").and_then(|s| s.as_f64()).unwrap_or(0.0) as f32;
    Some(SignalQuality {
        rssi_dbm: rssi as i32,
        snr_db: snr,
        gateway_count: rx.len().min(u8::MAX as usize) as u8,
    })
}

/// Embeds signal metadata into the stored payload under `signal`. No-op if the
/// payload root is not a JSON object.
fn merge_signal(raw_payload: &mut Value, signal: SignalQuality) {
    if let Value::Object(map) = raw_payload
        && let Ok(v) = serde_json::to_value(signal)
    {
        map.insert("signal".to_string(), v);
    }
}

/// `identifiers[]` is scanned, not indexed: TTN does not guarantee that
/// `device_ids` is the first entry.
fn pick_device(v: &Value) -> Result<String, MqttSubscriberError> {
    let direct = [
        "/data/end_device_ids/device_id",
        "/end_device_ids/device_id",
        "/device",
        "/deviceName",
    ];
    for p in direct {
        if let Some(s) = v.pointer(p).and_then(|x| x.as_str()) {
            return Ok(s.to_owned());
        }
    }
    if let Some(arr) = v.pointer("/identifiers").and_then(|x| x.as_array()) {
        for entry in arr {
            if let Some(s) = entry
                .pointer("/device_ids/device_id")
                .and_then(|x| x.as_str())
            {
                return Ok(s.to_owned());
            }
        }
    }
    Err(MqttSubscriberError::Decode("missing device id".into()))
}

fn build_ingest(
    model: &SensorModel,
    body: &Value,
    sensor_id: SensorId,
    parsers: &SensorParserRegistry,
) -> Result<ReadingIngest, MqttSubscriberError> {
    let name = model.name.as_str();
    match parsers.get(name) {
        Some(parser) => parser
            .parse(model, body, sensor_id)
            .map_err(|e| MqttSubscriberError::Decode(e.0)),
        None => Err(MqttSubscriberError::Decode(format!(
            "no parser registered for sensor model {name}"
        ))),
    }
}

#[derive(Debug, thiserror::Error)]
pub enum MqttSubscriberError {
    #[error("mqtt config missing required fields (broker_url, topic)")]
    MissingConfig,
    #[error("invalid broker url: {0}")]
    InvalidBrokerUrl(String),
    #[error("mqtt payload decode failed: {0}")]
    Decode(String),
    #[error("sensor service rejected message: {0}")]
    Service(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{Id, sensor_model::SensorModelName};
    use serde_json::json;

    #[test]
    fn unwrap_envelope_handles_ttn_and_flat() {
        let env = json!({"uplink_message": {"decoded_payload": {"device": "eui-1"}}});
        let v = unwrap_envelope(&env);
        assert_eq!(v["device"], "eui-1");

        let flat = json!({"device": "eui-2"});
        let v = unwrap_envelope(&flat);
        assert_eq!(v["device"], "eui-2");
    }

    #[test]
    fn unwrap_envelope_handles_as_up_data_forward() {
        let env = json!({
            "name": "as.up.data.forward",
            "data": {
                "end_device_ids": {"device_id": "eui-a8404107bf5e6409"},
                "uplink_message": {
                    "decoded_payload": {"avgHumid": 13.2, "avgTemperature": 13.8}
                }
            }
        });
        let v = unwrap_envelope(&env);
        assert_eq!(v["avgHumid"], 13.2);
        assert_eq!(v["avgTemperature"], 13.8);
    }

    #[test]
    fn pick_device_reads_as_up_data_forward_envelope() {
        let env = json!({
            "data": {"end_device_ids": {"device_id": "eui-a8404107bf5e6409"}}
        });
        assert_eq!(pick_device(&env).unwrap(), "eui-a8404107bf5e6409");
    }

    #[test]
    fn pick_device_reads_identifiers_envelope() {
        let env = json!({
            "identifiers": [
                {"device_ids": {"device_id": "eui-a8404131af5e6451"}}
            ]
        });
        assert_eq!(pick_device(&env).unwrap(), "eui-a8404131af5e6451");
    }

    #[test]
    fn pick_device_iterates_identifiers_when_device_ids_is_not_first() {
        let env = json!({
            "identifiers": [
                {"application_ids": {"application_id": "tbz-lns"}},
                {"gateway_ids": {"gateway_id": "gw-1"}},
                {"device_ids": {"device_id": "eui-a8404131af5e6451"}}
            ]
        });
        assert_eq!(pick_device(&env).unwrap(), "eui-a8404131af5e6451");
    }

    #[test]
    fn pick_device_falls_back_to_flat_device_field() {
        assert_eq!(pick_device(&json!({"device": "eui-x"})).unwrap(), "eui-x");
        assert_eq!(
            pick_device(&json!({"deviceName": "eui-y"})).unwrap(),
            "eui-y"
        );
    }

    #[test]
    fn pick_device_reports_missing_id() {
        let err = pick_device(&json!({})).unwrap_err();
        assert!(matches!(err, MqttSubscriberError::Decode(ref s) if s == "missing device id"));
    }

    #[test]
    fn build_ingest_rejects_unknown_model() {
        let model = SensorModel {
            id: Id::new_v7(),
            name: SensorModelName::new("UnknownModel").unwrap(),
            description: None,
            abilities: vec![],
        };
        let err = build_ingest(
            &model,
            &json!({"device": "x"}),
            SensorId::new("x").unwrap(),
            &SensorParserRegistry::empty(),
        )
        .unwrap_err();
        assert!(matches!(err, MqttSubscriberError::Decode(_)));
    }

    #[test]
    fn an_unknown_model_falls_back_to_the_module_parser() {
        use crate::service::sensor_parsers::{PayloadError, SensorPayloadParser};

        struct Fixed;
        impl SensorPayloadParser for Fixed {
            fn model_name(&self) -> &'static str {
                "Level-1"
            }
            fn parse(
                &self,
                _: &SensorModel,
                body: &Value,
                sensor_id: SensorId,
            ) -> Result<ReadingIngest, PayloadError> {
                Ok(ReadingIngest {
                    sensor_id,
                    raw_payload: body.clone(),
                    normalized: vec![],
                })
            }
        }

        let registry = SensorParserRegistry::new(vec![Arc::new(Fixed)]).unwrap();
        let model = SensorModel {
            id: Id::new_v7(),
            name: SensorModelName::new("Level-1").unwrap(),
            description: None,
            abilities: vec![],
        };
        let ingest = build_ingest(
            &model,
            &json!({"distance_cm": 12.0}),
            SensorId::new("eui-1").unwrap(),
            &registry,
        )
        .unwrap();
        assert_eq!(ingest.raw_payload["distance_cm"], 12.0);
    }

    #[test]
    fn extract_signal_picks_strongest_gateway() {
        let env = json!({
            "data": { "uplink_message": { "rx_metadata": [
                {"gateway_ids": {"gateway_id": "gw-1"}, "rssi": -119, "snr": -7.0},
                {"gateway_ids": {"gateway_id": "gw-2"}, "rssi": -104, "snr": 2.5}
            ]}}
        });
        let s = extract_signal(&env).expect("signal present");
        assert_eq!(s.rssi_dbm, -104);
        assert!((s.snr_db - 2.5).abs() < 1e-6);
        assert_eq!(s.gateway_count, 2);
    }

    #[test]
    fn extract_signal_none_without_rx_metadata() {
        assert!(extract_signal(&json!({"device": "eui-x"})).is_none());
    }

    #[test]
    fn merge_signal_adds_signal_key() {
        let mut payload = json!({"battery": 3.6});
        merge_signal(
            &mut payload,
            SignalQuality {
                rssi_dbm: -104,
                snr_db: 2.5,
                gateway_count: 2,
            },
        );
        assert_eq!(payload["signal"]["rssi_dbm"], -104);
        assert_eq!(payload["signal"]["gateway_count"], 2);
    }
}
