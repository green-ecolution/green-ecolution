use std::sync::Arc;

use module_kit::{
    access::ModuleAccess,
    ports::{Authorizer, UserDirectory},
};

use crate::{service::waste_bin_service::WasteBinService, settings::service::WasteSettingsService};

pub struct WasteHttpState {
    pub bins: Arc<WasteBinService>,
    pub settings: Arc<WasteSettingsService>,
    pub access: ModuleAccess,
    pub authorization: Arc<dyn Authorizer>,
    pub users: Arc<dyn UserDirectory>,
}
