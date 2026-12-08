use std::sync::Arc;

use module_kit::access::ObjectAccess;

use crate::{infra::pg_bin_state::PgBinStateRepository, service::fill_rules::FillRulesResolver};

pub struct WasteHttpState {
    pub states: Arc<PgBinStateRepository>,
    pub bins_access: ObjectAccess,
    pub fill_rules: Arc<FillRulesResolver>,
}
