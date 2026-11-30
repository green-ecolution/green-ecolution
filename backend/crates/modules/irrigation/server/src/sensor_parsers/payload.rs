//! Wire shapes of the soil sensors: the EcoDrizzler and the generic
//! per-reading shape the GES-1000 is normalized to.

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct EcoDrizzlerPayload {
    pub device: String,
    pub battery: f64,
    pub humidity: f64,
    pub temperature: f64,
    pub latitude: f64,
    pub longitude: f64,
    pub watermarks: Vec<WatermarkPayload>,
}

/// The resistance is kept for raw-data archival; the watering status reads
/// only the centibar value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct WatermarkPayload {
    pub depth: i32,
    pub resistance: i32,
    pub centibar: i32,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct GenericReadingPayload {
    pub device: String,
    #[serde(default)]
    pub battery: Option<f64>,
    pub readings: Vec<PayloadReading>,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct PayloadReading {
    pub ability: String,
    pub depth: i32,
    pub value: f64,
}
