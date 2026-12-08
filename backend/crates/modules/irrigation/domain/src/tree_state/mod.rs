//! The `TreeState` aggregate: what irrigation knows about a tree besides its master data.

mod repository;
mod snapshot;

use chrono::{DateTime, Datelike, Utc};

use domain::{Id, events::DomainEvent};
use trees_domain::{planting_year::PlantingYear, tree::Tree};

pub use repository::{TreeStateReader, TreeStateWriter};
#[doc(hidden)]
pub use snapshot::TreeStateSnapshot;

use crate::{
    cluster::{SoilCondition, TreeCluster},
    events::IrrigationEvent,
    sensor::{VolumetricReading, Watermark},
    tree::{TreeError, volumetric_calibration, watermark_calibration},
    watering_status::WateringStatus,
};

#[derive(Debug, Clone, PartialEq)]
pub struct TreeState {
    pub tree_id: Id<Tree>,
    cluster_id: Option<Id<TreeCluster>>,
    watering_status: WateringStatus,
    last_watered: Option<DateTime<Utc>>,
}

impl TreeState {
    pub fn empty(tree_id: Id<Tree>) -> Self {
        Self {
            tree_id,
            cluster_id: None,
            watering_status: WateringStatus::Unknown,
            last_watered: None,
        }
    }

    #[doc(hidden)]
    pub fn reconstitute(snap: TreeStateSnapshot) -> Self {
        Self {
            tree_id: Id::new(snap.tree_id),
            cluster_id: snap.cluster_id.map(Id::new),
            watering_status: snap.watering_status,
            last_watered: snap.last_watered,
        }
    }

    pub fn cluster_id(&self) -> Option<Id<TreeCluster>> {
        self.cluster_id
    }

    pub fn watering_status(&self) -> WateringStatus {
        self.watering_status
    }

    pub fn last_watered(&self) -> Option<DateTime<Utc>> {
        self.last_watered
    }

    pub fn move_to_cluster(&mut self, target: Option<Id<TreeCluster>>) -> Vec<DomainEvent> {
        if self.cluster_id == target {
            return vec![];
        }
        let from = self.cluster_id;
        self.cluster_id = target;
        vec![
            IrrigationEvent::TreeMovedBetweenClusters {
                tree_id: self.event_tree_id(),
                from,
                to: target,
            }
            .into_domain(),
        ]
    }

    /// Without a sensor nothing measures this tree any more.
    pub fn forget_watering_status(&mut self) -> Vec<DomainEvent> {
        self.record_watering_status(WateringStatus::Unknown)
    }

    pub fn record_watering_status(&mut self, status: WateringStatus) -> Vec<DomainEvent> {
        if self.watering_status == status {
            return vec![];
        }
        self.watering_status = status;
        vec![
            IrrigationEvent::TreeWateringStatusChanged {
                tree_id: self.event_tree_id(),
                cluster_id: self.cluster_id,
                new_status: status,
            }
            .into_domain(),
        ]
    }

    pub fn mark_watered_at(&mut self, ts: DateTime<Utc>) {
        self.last_watered = Some(ts);
    }

    /// Records a completed manual watering: timestamp plus [`WateringStatus::JustWatered`].
    ///
    /// Deliberately emits no `TreeWateringStatusChanged`. The cluster status is
    /// set explicitly by the same flow, and re-running the majority vote here
    /// would reset a cluster without sensor-backed trees to `Unknown`.
    pub fn mark_just_watered(&mut self, ts: DateTime<Utc>) {
        self.mark_watered_at(ts);
        self.watering_status = WateringStatus::JustWatered;
    }

    /// Drops [`WateringStatus::JustWatered`] once its grace period has passed.
    /// Returns whether the status changed, so callers can skip the write.
    ///
    /// Falls back to `Unknown` rather than a sensor-derived value: deriving one
    /// needs readings this aggregate does not have, and the next reading
    /// overwrites it anyway. Emits no event for the same reason as
    /// [`TreeState::mark_just_watered`].
    pub fn expire_just_watered(&mut self) -> bool {
        if self.watering_status != WateringStatus::JustWatered {
            return false;
        }
        self.watering_status = WateringStatus::Unknown;
        true
    }

    /// Derives a [`WateringStatus`] from three Watermark readings (tension at
    /// 30/60/90 cm) and the tree's age; the worst per-depth score wins. See
    /// `watermark_calibration` for the threshold tables and lifecycle rules.
    pub fn status_from_watermarks(
        planting_year: PlantingYear,
        watermarks: &[Watermark],
        today: DateTime<Utc>,
    ) -> Result<WateringStatus, TreeError> {
        if planting_year.is_future(today) {
            return Err(TreeError::NotYetPlanted);
        }
        let (w30, w60, w90) = watermark_calibration::sort_watermarks(watermarks)?;
        let lifetime = (today.year() as i64) - (planting_year.year() as i64);
        let tuning = watermark_calibration::PhaseTuning::for_year(lifetime)?;
        let scores = tuning.score(w30.centibar, w60.centibar, w90.centibar);

        let worst = scores.iter().copied().max().expect("scores has 3 elements");
        Ok(match worst {
            0 => WateringStatus::Good,
            1 => WateringStatus::Moderate,
            _ => WateringStatus::Bad,
        })
    }

    /// Derives a [`WateringStatus`] from volumetric soil-moisture readings, the
    /// cluster's KA5 `soil` type and the tree's age.
    pub fn status_from_volumetric(
        planting_year: PlantingYear,
        readings: &[VolumetricReading],
        soil: SoilCondition,
        today: DateTime<Utc>,
    ) -> Result<WateringStatus, TreeError> {
        if planting_year.is_future(today) {
            return Err(TreeError::NotYetPlanted);
        }
        let lifetime = (today.year() as i64) - (planting_year.year() as i64);
        volumetric_calibration::classify(readings, soil, lifetime)
    }

    // Irrigation events still key trees by the irrigation `Tree` id; same uuid.
    fn event_tree_id(&self) -> Id<crate::tree::Tree> {
        Id::new(self.tree_id.value())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sensor::{VolumetricReading, Watermark};
    use crate::tree::TreeError;
    use chrono::{DateTime, TimeZone, Utc};

    fn empty_state() -> TreeState {
        TreeState::empty(Id::new_v7())
    }

    fn year(y: u32) -> PlantingYear {
        PlantingYear::reconstitute(y)
    }

    #[test]
    fn an_empty_state_is_unknown_without_cluster() {
        let s = empty_state();
        assert!(s.cluster_id().is_none());
        assert_eq!(s.watering_status(), WateringStatus::Unknown);
        assert!(s.last_watered().is_none());
    }

    #[test]
    fn move_to_same_cluster_is_noop() {
        let mut s = empty_state();
        assert!(s.move_to_cluster(None).is_empty());
        assert!(s.cluster_id().is_none());
    }

    #[test]
    fn move_to_new_cluster_emits_event_and_updates() {
        let mut s = empty_state();
        let target: Id<TreeCluster> = Id::new_v7();
        let events = s.move_to_cluster(Some(target));
        assert_eq!(s.cluster_id(), Some(target));
        assert_eq!(events.len(), 1);
        match IrrigationEvent::from_domain(&events[0]) {
            Some(IrrigationEvent::TreeMovedBetweenClusters { tree_id, from, to }) => {
                assert_eq!(tree_id.value(), s.tree_id.value());
                assert_eq!(*from, None);
                assert_eq!(*to, Some(target));
            }
            other => panic!("expected TreeMovedBetweenClusters, got {other:?}"),
        }
    }

    #[test]
    fn move_out_of_cluster_emits_event_with_from_and_to_none() {
        let mut s = empty_state();
        let a: Id<TreeCluster> = Id::new_v7();
        s.move_to_cluster(Some(a));
        let events = s.move_to_cluster(None);
        assert!(s.cluster_id().is_none());
        match IrrigationEvent::from_domain(&events[0]) {
            Some(IrrigationEvent::TreeMovedBetweenClusters { from, to, .. }) => {
                assert_eq!(*from, Some(a));
                assert_eq!(*to, None);
            }
            other => panic!("expected TreeMovedBetweenClusters, got {other:?}"),
        }
    }

    #[test]
    fn record_watering_status_change_emits_event() {
        let mut s = empty_state();
        let events = s.record_watering_status(WateringStatus::Good);
        assert_eq!(s.watering_status(), WateringStatus::Good);
        assert!(matches!(
            IrrigationEvent::from_domain(&events[0]),
            Some(IrrigationEvent::TreeWateringStatusChanged {
                new_status: WateringStatus::Good,
                ..
            })
        ));
    }

    #[test]
    fn record_watering_status_same_value_is_noop() {
        let mut s = empty_state();
        let _ = s.record_watering_status(WateringStatus::Good);
        assert!(s.record_watering_status(WateringStatus::Good).is_empty());
    }

    #[test]
    fn forget_watering_status_resets_to_unknown() {
        let mut s = empty_state();
        let _ = s.record_watering_status(WateringStatus::Good);
        let events = s.forget_watering_status();
        assert_eq!(s.watering_status(), WateringStatus::Unknown);
        assert!(matches!(
            IrrigationEvent::from_domain(&events[0]),
            Some(IrrigationEvent::TreeWateringStatusChanged {
                new_status: WateringStatus::Unknown,
                ..
            })
        ));
        assert!(s.forget_watering_status().is_empty());
    }

    #[test]
    fn mark_watered_at_sets_timestamp() {
        let mut s = empty_state();
        let ts = Utc::now();
        s.mark_watered_at(ts);
        assert_eq!(s.last_watered(), Some(ts));
    }

    #[test]
    fn mark_just_watered_sets_status_and_timestamp_without_event() {
        let mut s = empty_state();
        let _ = s.record_watering_status(WateringStatus::Bad);
        let ts = Utc::now();
        s.mark_just_watered(ts);
        assert_eq!(s.watering_status(), WateringStatus::JustWatered);
        assert_eq!(s.last_watered(), Some(ts));
    }

    #[test]
    fn expire_just_watered_falls_back_to_unknown() {
        let mut s = empty_state();
        s.mark_just_watered(Utc::now());
        assert!(s.expire_just_watered());
        assert_eq!(s.watering_status(), WateringStatus::Unknown);
    }

    #[test]
    fn expire_just_watered_leaves_other_statuses_untouched() {
        let mut s = empty_state();
        let _ = s.record_watering_status(WateringStatus::Moderate);
        assert!(!s.expire_just_watered());
        assert_eq!(s.watering_status(), WateringStatus::Moderate);
    }

    #[test]
    fn reconstitute_restores_every_field() {
        let tree_id = uuid::Uuid::now_v7();
        let cluster_id = uuid::Uuid::now_v7();
        let ts = Utc::now();
        let s = TreeState::reconstitute(TreeStateSnapshot {
            tree_id,
            cluster_id: Some(cluster_id),
            watering_status: WateringStatus::Bad,
            last_watered: Some(ts),
        });
        assert_eq!(s.tree_id.value(), tree_id);
        assert_eq!(s.cluster_id().map(|c| c.value()), Some(cluster_id));
        assert_eq!(s.watering_status(), WateringStatus::Bad);
        assert_eq!(s.last_watered(), Some(ts));
    }

    fn wm(depth: i32, centibar: i32) -> Watermark {
        Watermark { depth, centibar }
    }

    fn jan_first(y: i32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(y, 1, 1, 0, 0, 0).unwrap()
    }

    #[test]
    fn watering_status_year0_and_1_share_default_thresholds() {
        let today = jan_first(2024);
        let dry = [wm(30, 50), wm(60, 50), wm(90, 50)];
        assert_eq!(
            TreeState::status_from_watermarks(year(2024), &dry, today).unwrap(),
            WateringStatus::Bad
        );
        let wet = [wm(30, 5), wm(60, 5), wm(90, 5)];
        assert_eq!(
            TreeState::status_from_watermarks(year(2024), &wet, today).unwrap(),
            WateringStatus::Good
        );
        let moderate = [wm(30, 28), wm(60, 5), wm(90, 5)];
        assert_eq!(
            TreeState::status_from_watermarks(year(2024), &moderate, today).unwrap(),
            WateringStatus::Moderate
        );
    }

    #[test]
    fn watering_status_year2_uses_wider_depth30_band() {
        let today = jan_first(2024);
        let below = [wm(30, 60), wm(60, 5), wm(90, 5)];
        assert_eq!(
            TreeState::status_from_watermarks(year(2022), &below, today).unwrap(),
            WateringStatus::Good
        );
        let inside = [wm(30, 70), wm(60, 5), wm(90, 5)];
        assert_eq!(
            TreeState::status_from_watermarks(year(2022), &inside, today).unwrap(),
            WateringStatus::Moderate
        );
    }

    #[test]
    fn watering_status_year3_has_no_moderate() {
        let today = jan_first(2024);
        let high_d30 = [wm(30, 200), wm(60, 5), wm(90, 5)];
        assert_eq!(
            TreeState::status_from_watermarks(year(2021), &high_d30, today).unwrap(),
            WateringStatus::Good
        );
        let bad_d60 = [wm(30, 100), wm(60, 100), wm(90, 5)];
        assert_eq!(
            TreeState::status_from_watermarks(year(2021), &bad_d60, today).unwrap(),
            WateringStatus::Bad
        );
    }

    #[test]
    fn watering_status_beyond_year3_rejects() {
        let any = [wm(30, 5), wm(60, 5), wm(90, 5)];
        assert_eq!(
            TreeState::status_from_watermarks(year(2020), &any, jan_first(2025)).unwrap_err(),
            TreeError::BeyondMonitoring
        );
    }

    #[test]
    fn watering_status_rejects_malformed_watermark_set() {
        let today = jan_first(2024);
        let only_two = [wm(30, 5), wm(60, 5)];
        assert_eq!(
            TreeState::status_from_watermarks(year(2024), &only_two, today).unwrap_err(),
            TreeError::MalformedWatermarks
        );
        let wrong_depth = [wm(30, 5), wm(45, 5), wm(90, 5)];
        assert_eq!(
            TreeState::status_from_watermarks(year(2024), &wrong_depth, today).unwrap_err(),
            TreeError::MalformedWatermarks
        );
    }

    #[test]
    fn watering_status_takes_worst_among_depths() {
        let mixed = [wm(30, 5), wm(60, 28), wm(90, 50)];
        assert_eq!(
            TreeState::status_from_watermarks(year(2024), &mixed, jan_first(2024)).unwrap(),
            WateringStatus::Bad
        );
    }

    #[test]
    fn volumetric_status_uses_soil_and_age() {
        use crate::cluster::SoilCondition;
        let today = "2025-06-01T00:00:00Z".parse::<DateTime<Utc>>().unwrap();
        let readings = [
            VolumetricReading {
                depth_cm: 40,
                moisture_percent: 25.0,
            },
            VolumetricReading {
                depth_cm: 80,
                moisture_percent: 15.0,
            },
        ];
        assert_eq!(
            TreeState::status_from_volumetric(year(2020), &readings, SoilCondition::Uu, today)
                .unwrap(),
            WateringStatus::Bad
        );
    }

    #[test]
    fn watermark_status_rejects_a_tree_planted_in_the_future() {
        let readings = [wm(30, 5), wm(60, 5), wm(90, 5)];
        assert_eq!(
            TreeState::status_from_watermarks(year(2030), &readings, jan_first(2026)),
            Err(TreeError::NotYetPlanted)
        );
    }

    #[test]
    fn volumetric_status_rejects_a_tree_planted_in_the_future() {
        use crate::cluster::SoilCondition;
        let readings = [VolumetricReading {
            depth_cm: 40,
            moisture_percent: 25.0,
        }];
        assert_eq!(
            TreeState::status_from_volumetric(
                year(2030),
                &readings,
                SoilCondition::Uu,
                jan_first(2026)
            ),
            Err(TreeError::NotYetPlanted)
        );
    }
}
