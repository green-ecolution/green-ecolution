use trees_domain::planting_year::{MAX_PLANTING_YEAR, MIN_PLANTING_YEAR, PlantingYear};
use trees_domain::values::{Species, TreeNumber};
use wasm_bindgen::prelude::*;

use crate::field_validators::finish;

#[wasm_bindgen(js_name = treesValidateSpecies)]
pub fn validate_species(value: &str) -> Result<JsValue, JsError> {
    finish(Species::new(value), "species")
}

#[wasm_bindgen(js_name = treesValidateTreeNumber)]
pub fn validate_tree_number(value: &str) -> Result<JsValue, JsError> {
    finish(TreeNumber::new(value), "number")
}

#[wasm_bindgen(js_name = treesValidatePlantingYear)]
pub fn validate_planting_year(year: u32) -> Result<JsValue, JsError> {
    finish(PlantingYear::new(year), "plantingYear")
}

/// Exposed so input controls can constrain their steppers to the same range the
/// domain enforces, instead of restating the bounds in TypeScript.
#[wasm_bindgen(js_name = treesPlantingYearMin)]
pub fn planting_year_min() -> u32 {
    MIN_PLANTING_YEAR
}

#[wasm_bindgen(js_name = treesPlantingYearMax)]
pub fn planting_year_max() -> u32 {
    MAX_PLANTING_YEAR
}

/// Whether the planting still lies ahead, by the same rule the backend uses to
/// refuse a sensor.
#[wasm_bindgen(js_name = treesPlantingYearIsFuture)]
pub fn planting_year_is_future(year: u32) -> bool {
    PlantingYear::reconstitute(year).is_future(chrono::Utc::now())
}

#[cfg(test)]
mod tests {
    use chrono::{Datelike, Utc};

    use super::*;

    #[test]
    fn the_bounds_match_the_domain_range() {
        assert_eq!(planting_year_min(), 1900);
        assert_eq!(planting_year_max(), 2100);
    }

    #[test]
    fn future_years_are_flagged_by_the_domain_rule() {
        let this_year = Utc::now().year() as u32;
        assert!(planting_year_is_future(this_year + 1));
        assert!(!planting_year_is_future(this_year));
    }
}
