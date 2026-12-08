use serde::Serialize;
use waste_domain::{bin_state::BinState, fill::FillState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FillStateDto {
    Empty,
    Normal,
    Full,
    Unknown,
}

impl From<FillState> for FillStateDto {
    fn from(state: FillState) -> Self {
        match state {
            FillState::Empty => Self::Empty,
            FillState::Normal => Self::Normal,
            FillState::Full => Self::Full,
            FillState::Unknown => Self::Unknown,
        }
    }
}

/// What waste knows about one bin.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct BinStateResponse {
    pub fill_state: FillStateDto,
    /// Last measured fill level, rounded to whole percent.
    #[schema(example = 75, minimum = 0, maximum = 100, nullable)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill_percent: Option<i32>,
    #[schema(example = "2026-11-02T08:00:00+00:00", nullable)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill_measured_at: Option<String>,
    #[schema(example = "2026-11-02T09:30:00+00:00", nullable)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_emptied_at: Option<String>,
}

impl BinStateResponse {
    pub fn new(state: &BinState, fill_state: FillState) -> Self {
        let fill = state.fill();
        Self {
            fill_state: fill_state.into(),
            fill_percent: fill.map(|f| (f.fraction * 100.0).round() as i32),
            fill_measured_at: fill.map(|f| f.measured_at.to_rfc3339()),
            last_emptied_at: state.last_emptied_at().map(|at| at.to_rfc3339()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::Id;
    use uuid::Uuid;

    #[test]
    fn a_state_without_measurement_has_no_percent() {
        let state = BinState::empty(Id::new(Uuid::now_v7()));
        let response = BinStateResponse::new(&state, FillState::Unknown);
        assert_eq!(response.fill_percent, None);
        assert_eq!(response.fill_state, FillStateDto::Unknown);
    }
}
