use bins_domain::values::{BinDepth, BinNumber, BinVolume};
use wasm_bindgen::prelude::*;

use crate::field_validators::{finish, report, whole_number_issue};
use crate::issue::ValidationIssue;

fn bin_depth_issue(centimeters: f64) -> Option<ValidationIssue> {
    whole_number_issue(centimeters, "bins.bin.depth", "depthCm", BinDepth::new)
}

#[wasm_bindgen(js_name = binsValidateBinNumber)]
pub fn validate_bin_number(value: &str) -> Result<JsValue, JsError> {
    finish(BinNumber::new(value), "number")
}

#[wasm_bindgen(js_name = binsValidateBinVolume)]
pub fn validate_bin_volume(liters: f64) -> Result<JsValue, JsError> {
    finish(BinVolume::new(liters), "volumeLiters")
}

#[wasm_bindgen(js_name = binsValidateBinDepth)]
pub fn validate_bin_depth(centimeters: f64) -> Result<JsValue, JsError> {
    report(bin_depth_issue(centimeters))
}

#[wasm_bindgen(js_name = binsBinVolumeMin)]
pub fn bin_volume_min() -> f64 {
    BinVolume::MIN
}

#[wasm_bindgen(js_name = binsBinVolumeMax)]
pub fn bin_volume_max() -> f64 {
    BinVolume::MAX
}

#[wasm_bindgen(js_name = binsBinDepthMin)]
pub fn bin_depth_min() -> f64 {
    BinDepth::MIN as f64
}

#[wasm_bindgen(js_name = binsBinDepthMax)]
pub fn bin_depth_max() -> f64 {
    BinDepth::MAX as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fractional_depth_is_invalid_format() {
        let issue = bin_depth_issue(12.5).expect("12.5 must be rejected");
        assert_eq!(issue.path, "depthCm");
        assert_eq!(issue.key, "bins.bin.depth.invalidFormat");
    }

    #[test]
    fn a_whole_depth_in_range_passes() {
        assert!(bin_depth_issue(120.0).is_none());
    }

    #[test]
    fn a_nan_depth_is_rejected() {
        assert!(bin_depth_issue(f64::NAN).is_some());
    }
}
