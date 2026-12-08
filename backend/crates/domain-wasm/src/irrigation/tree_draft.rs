use wasm_bindgen::prelude::*;

/// Forwards to the trees module's own validator until the frontend imports it.
#[wasm_bindgen(js_name = irrigationValidateTreeDraft)]
pub fn validate_tree_draft(input: JsValue) -> Result<JsValue, JsError> {
    crate::trees::tree_draft::validate_tree_draft(input)
}
