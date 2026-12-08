//! The `BinState` aggregate: what the waste module knows about a bin besides its master data.
//!
//! Invariants:
//! - A reading not newer than the recorded one, or one no container can produce, changes nothing.
//! - The last emptying only moves forward.

mod repository;
mod snapshot;

use chrono::{DateTime, Utc};

use bins_domain::{bin::Bin, values::BinDepth};
use domain::Id;

pub use repository::{BinStateReader, BinStateWriter};
#[doc(hidden)]
pub use snapshot::BinStateSnapshot;

use crate::fill::{FillMeasurement, FillState, derive_fill_state, fill_from_distance};
use crate::settings::FullThreshold;

#[derive(Debug, Clone)]
pub struct BinState {
    pub bin_id: Id<Bin>,
    fill: Option<FillMeasurement>,
    last_emptied_at: Option<DateTime<Utc>>,
}

impl BinState {
    pub fn empty(bin_id: Id<Bin>) -> Self {
        Self {
            bin_id,
            fill: None,
            last_emptied_at: None,
        }
    }

    #[doc(hidden)]
    pub fn reconstitute(snap: BinStateSnapshot) -> Self {
        let fill = match (snap.fill_fraction, snap.fill_measured_at) {
            (Some(fraction), Some(measured_at)) => Some(FillMeasurement {
                fraction,
                measured_at,
            }),
            _ => None,
        };
        Self {
            bin_id: Id::new(snap.bin_id),
            fill,
            last_emptied_at: snap.last_emptied_at,
        }
    }

    pub fn fill(&self) -> Option<FillMeasurement> {
        self.fill
    }

    pub fn last_emptied_at(&self) -> Option<DateTime<Utc>> {
        self.last_emptied_at
    }

    pub fn record_fill_level(
        &mut self,
        distance_cm: f64,
        depth: BinDepth,
        measured_at: DateTime<Utc>,
    ) -> bool {
        if self.fill.is_some_and(|f| measured_at <= f.measured_at) {
            return false;
        }
        let Some(fraction) = fill_from_distance(distance_cm, depth) else {
            return false;
        };
        self.fill = Some(FillMeasurement {
            fraction,
            measured_at,
        });
        true
    }

    pub fn mark_emptied(&mut self, at: DateTime<Utc>) {
        if self.last_emptied_at.is_none_or(|current| at > current) {
            self.last_emptied_at = Some(at);
        }
    }

    pub fn fill_state(
        &self,
        threshold: FullThreshold,
        now: DateTime<Utc>,
        stale_after: chrono::Duration,
    ) -> FillState {
        derive_fill_state(self.fill, self.last_emptied_at, threshold, now, stale_after)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, TimeZone};
    use uuid::Uuid;

    fn state() -> BinState {
        BinState::empty(Id::new(Uuid::now_v7()))
    }
    fn depth(cm: i64) -> BinDepth {
        BinDepth::new(cm).unwrap()
    }
    fn at(h: i64) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, 2, 8, 0, 0).unwrap() + Duration::hours(h)
    }

    #[test]
    fn an_empty_state_is_unknown() {
        let s = state();
        assert!(s.fill().is_none());
        assert!(s.last_emptied_at().is_none());
        assert_eq!(
            s.fill_state(FullThreshold::new(80).unwrap(), at(0), Duration::hours(6)),
            FillState::Unknown
        );
    }

    #[test]
    fn a_reading_sets_the_fill_from_the_depth() {
        let mut s = state();
        assert!(s.record_fill_level(30.0, depth(120), at(0)));
        assert_eq!(s.fill().unwrap().fraction, 0.75);
    }

    #[test]
    fn an_older_reading_does_not_overwrite_a_newer_one() {
        let mut s = state();
        s.record_fill_level(10.0, depth(100), at(2));
        assert!(!s.record_fill_level(90.0, depth(100), at(1)));
        assert_eq!(s.fill().unwrap().fraction, 0.9);
    }

    #[test]
    fn an_implausible_reading_changes_nothing() {
        let mut s = state();
        assert!(!s.record_fill_level(-5.0, depth(100), at(0)));
        assert!(s.fill().is_none());
    }

    #[test]
    fn emptying_is_recorded_and_wins_over_the_last_reading() {
        let mut s = state();
        s.record_fill_level(5.0, depth(100), at(0));
        s.mark_emptied(at(1));
        assert_eq!(
            s.fill_state(FullThreshold::new(80).unwrap(), at(2), Duration::hours(6)),
            FillState::Empty
        );
    }

    #[test]
    fn an_earlier_emptying_than_the_recorded_one_is_ignored() {
        let mut s = state();
        s.mark_emptied(at(3));
        s.mark_emptied(at(1));
        assert_eq!(s.last_emptied_at(), Some(at(3)));
    }

    #[test]
    fn reconstitute_needs_both_fill_columns() {
        let snap = BinStateSnapshot {
            bin_id: Uuid::now_v7(),
            fill_fraction: Some(0.5),
            fill_measured_at: None,
            last_emptied_at: Some(at(1)),
        };
        let s = BinState::reconstitute(snap);
        assert!(s.fill().is_none());
        assert_eq!(s.last_emptied_at(), Some(at(1)));
    }
}
