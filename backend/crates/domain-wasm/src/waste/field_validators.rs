use wasm_bindgen::prelude::*;
use waste_domain::settings::FullThreshold;

use crate::field_validators::{report, whole_number_issue};
use crate::issue::ValidationIssue;

fn full_threshold_issue(percent: f64) -> Option<ValidationIssue> {
    whole_number_issue(
        percent,
        "waste.settings.full_threshold",
        "fullThresholdPercent",
        FullThreshold::new,
    )
}

#[wasm_bindgen(js_name = wasteValidateFullThreshold)]
pub fn validate_full_threshold(percent: f64) -> Result<JsValue, JsError> {
    report(full_threshold_issue(percent))
}

#[wasm_bindgen(js_name = wasteFullThresholdMin)]
pub fn full_threshold_min() -> f64 {
    FullThreshold::MIN as f64
}

#[wasm_bindgen(js_name = wasteFullThresholdMax)]
pub fn full_threshold_max() -> f64 {
    FullThreshold::MAX as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fractional_threshold_is_invalid_format() {
        let issue = full_threshold_issue(80.5).expect("80.5 must be rejected");
        assert_eq!(issue.path, "fullThresholdPercent");
        assert_eq!(issue.key, "waste.settings.full_threshold.invalidFormat");
    }

    #[test]
    fn a_threshold_outside_the_range_is_out_of_range() {
        assert_eq!(
            full_threshold_issue(0.0).unwrap().key,
            "waste.settings.full_threshold.outOfRange"
        );
        assert!(full_threshold_issue(80.0).is_none());
    }
}
