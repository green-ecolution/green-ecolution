use std::ops::RangeInclusive;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::{
    RepositoryError,
    sensor::{
        Sensor, SensorDraft, SensorId, SensorSearchQuery, SensorView,
        data::{
            DepthSeries, DepthValue, SensorReading, SensorReadingDraft, SensorReadingView,
            SeriesBucket,
        },
    },
    sensor_model::AbilityKey,
    shared::pagination::{Page, Pagination, SearchPage},
    target::TargetRef,
};

#[derive(Debug, Clone)]
pub struct NormalizedValue {
    pub model_ability_id: uuid::Uuid,
    pub value: rust_decimal::Decimal,
    /// `None` = plausible. Set by `SensorService::ingest_reading`; every other
    /// producer leaves it empty.
    pub issue: Option<crate::sensor::plausibility::PlausibilityIssue>,
}

/// Newest plausible value of one model ability, used by the jump rule.
#[derive(Debug, Clone)]
pub struct LastPlausibleValue {
    pub model_ability_id: uuid::Uuid,
    pub value: rust_decimal::Decimal,
    pub recorded_at: DateTime<Utc>,
}

/// Read-side access to sensors, including aggregate hydration and the
/// HTTP-friendly [`SensorView`] read model.
#[async_trait]
pub trait SensorReader: Send + Sync {
    async fn by_id(&self, id: &SensorId) -> Result<Sensor, RepositoryError>;
    async fn by_ids(&self, ids: &[SensorId]) -> Result<Vec<Sensor>, RepositoryError>;
    /// The sensor attached to `target`, if any.
    async fn by_target(&self, target: &TargetRef) -> Result<Option<Sensor>, RepositoryError>;

    /// Returns [`SensorView`] — includes audit timestamps and latest reading.
    async fn view_by_id(&self, id: &SensorId) -> Result<SensorView, RepositoryError>;
    async fn view_by_ids(&self, ids: &[SensorId]) -> Result<Vec<SensorView>, RepositoryError>;
    async fn view_search(
        &self,
        query: SensorSearchQuery,
        pagination: Pagination,
    ) -> Result<SearchPage<SensorView>, RepositoryError>;
}

/// Write-side access to sensors.
#[async_trait]
pub trait SensorWriter: Send + Sync {
    async fn save_new(&self, draft: SensorDraft) -> Result<Sensor, RepositoryError>;
    async fn save(&self, sensor: &Sensor) -> Result<(), RepositoryError>;
    async fn delete(&self, id: &SensorId) -> Result<(), RepositoryError>;
}

/// Read-side access to sensor time-series readings.
#[async_trait]
pub trait SensorReadingReader: Send + Sync {
    async fn history(
        &self,
        sensor_id: &SensorId,
        limit: i64,
    ) -> Result<Vec<SensorReading>, RepositoryError>;
    async fn latest(&self, sensor_id: &SensorId) -> Result<Option<SensorReading>, RepositoryError>;

    /// Newest plausible value of each model ability of this sensor.
    async fn last_plausible_values(
        &self,
        sensor_id: &SensorId,
    ) -> Result<Vec<LastPlausibleValue>, RepositoryError>;

    /// Most recent flagged values of this sensor, newest first.
    async fn quality_issues(
        &self,
        sensor_id: &SensorId,
        limit: i64,
    ) -> Result<Vec<crate::sensor::plausibility::ReadingQualityIssue>, RepositoryError>;

    async fn view_history(
        &self,
        sensor_id: &SensorId,
        pagination: Pagination,
        since: Option<DateTime<Utc>>,
        until: Option<DateTime<Utc>>,
    ) -> Result<Page<SensorReadingView>, RepositoryError>;

    /// Per-depth plausible values of `ability` in the sensor's most recent
    /// reading.
    async fn latest_values(
        &self,
        sensor_id: &SensorId,
        ability: &AbilityKey,
    ) -> Result<Vec<DepthValue>, RepositoryError>;

    /// Bucketed plausible values of `ability` (mean/min/max per depth) of
    /// this sensor.
    async fn series(
        &self,
        sensor_id: &SensorId,
        ability: &AbilityKey,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
        bucket: SeriesBucket,
    ) -> Result<Vec<DepthSeries>, RepositoryError>;

    /// Bucketed values of `ability` (mean/min/max per depth) pooled over the
    /// sensors attached to the given targets. Attachments and readings are read
    /// in one statement, so a concurrent attach or detach cannot mix states;
    /// `targets` is the caller's snapshot and is not re-checked.
    /// Pools raw values: the plausibility flag is ignored, only values within
    /// `accept` count.
    async fn pooled_series(
        &self,
        targets: &[TargetRef],
        ability: &AbilityKey,
        accept: RangeInclusive<f64>,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
        bucket: SeriesBucket,
    ) -> Result<Vec<DepthSeries>, RepositoryError>;
}

/// Write-side access to sensor readings.
#[async_trait]
pub trait SensorReadingWriter: Send + Sync {
    async fn record(&self, draft: SensorReadingDraft) -> Result<(), RepositoryError>;

    /// Persist a raw reading alongside its normalized per-ability values.
    async fn record_with_normalized(
        &self,
        sensor_id: &SensorId,
        raw: serde_json::Value,
        normalized: &[NormalizedValue],
    ) -> Result<(), RepositoryError>;
}
