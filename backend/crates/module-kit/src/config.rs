use domain::module::ModuleKey;

/// The module's own `modules.<key>` section.
#[derive(Clone, Debug)]
pub struct ModuleConfig {
    key: ModuleKey,
    /// Kept as `config::Value`: env overrides arrive as strings and only the
    /// config crate's deserializer coerces them into the module's number fields.
    extra: config::Value,
}

impl ModuleConfig {
    /// `default_enabled` is dropped: it feeds the core's activation switch, and a
    /// module rejecting unknown fields would otherwise refuse it.
    pub fn new(key: ModuleKey, mut section: config::Map<String, config::Value>) -> Self {
        section.remove("default_enabled");
        Self {
            key,
            extra: config::Value::new(None, config::ValueKind::Table(section)),
        }
    }

    pub fn key(&self) -> &ModuleKey {
        &self.key
    }

    /// An empty section deserializes like an absent one, so every field falls
    /// back to its serde default.
    pub fn deserialize<T: serde::de::DeserializeOwned>(&self) -> Result<T, config::ConfigError> {
        self.extra.clone().try_deserialize()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Deserialize, Debug, PartialEq)]
    #[serde(deny_unknown_fields)]
    struct Alpha {
        #[serde(default)]
        demand: u32,
    }

    fn section(overrides: &[(&str, &str)]) -> config::Map<String, config::Value> {
        let mut builder = config::Config::builder();
        for (k, v) in overrides {
            builder = builder.set_override(*k, *v).unwrap();
        }
        builder.build().unwrap().get("alpha").unwrap_or_default()
    }

    fn alpha(overrides: &[(&str, &str)]) -> ModuleConfig {
        ModuleConfig::new(ModuleKey::new("alpha").unwrap(), section(overrides))
    }

    #[test]
    fn strings_coerce_into_number_fields() {
        let config: Alpha = alpha(&[("alpha.demand", "90")]).deserialize().unwrap();
        assert_eq!(config, Alpha { demand: 90 });
    }

    #[test]
    fn default_enabled_never_reaches_the_module() {
        let config: Alpha = alpha(&[("alpha.default_enabled", "true")])
            .deserialize()
            .unwrap();
        assert_eq!(config, Alpha { demand: 0 });
    }
}
