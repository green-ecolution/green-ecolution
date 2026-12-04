use std::sync::Arc;

use module_kit::access::ObjectAccess;

use crate::service::waste_bin_service::WasteBinService;

pub struct WasteHttpState {
    pub bins: Arc<WasteBinService>,
    pub bins_access: ObjectAccess,
}
