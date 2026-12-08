use std::sync::Arc;

use module_kit::{access::ObjectAccess, list::contributed::ObjectFilters};

use crate::service::bin_service::BinService;

pub struct BinsHttpState {
    pub bins: Arc<BinService>,
    pub bins_access: ObjectAccess,
    pub filters: ObjectFilters,
}
