use std::sync::Arc;

use chrono::Duration;
use domain::{Id, RepositoryError, organization::Organization, settings::SettingsResolver};
use waste_domain::settings::FullThreshold;

use module_kit::settings::ModuleSettingsReader;

use crate::settings::FULL_THRESHOLD;

/// What an organization's settings say about when a bin counts as full or its reading as stale.
#[derive(Debug, Clone, Copy)]
pub struct FillRules {
    pub threshold: FullThreshold,
    pub stale_after: Duration,
}

pub struct FillRulesResolver {
    settings: Arc<dyn SettingsResolver>,
    waste_settings: Arc<dyn ModuleSettingsReader>,
}

impl FillRulesResolver {
    pub fn new(
        settings: Arc<dyn SettingsResolver>,
        waste_settings: Arc<dyn ModuleSettingsReader>,
    ) -> Self {
        Self {
            settings,
            waste_settings,
        }
    }

    pub async fn rules_for(&self, org: Id<Organization>) -> Result<FillRules, RepositoryError> {
        let effective = self.settings.effective_for(org).await?;
        let threshold = self
            .waste_settings
            .resolve(org)
            .await?
            .get(&FULL_THRESHOLD)?;
        Ok(FillRules {
            threshold,
            stale_after: Duration::seconds(effective.sensor_offline_after.seconds()),
        })
    }
}
