use domain::module::ModuleKey;

use crate::module::ModuleBuildError;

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
    pub fn parse<T: serde::de::DeserializeOwned>(&self) -> Result<T, ModuleBuildError> {
        self.deserialize().map_err(|e| ModuleBuildError {
            module: self.key.clone(),
            reason: format!("invalid modules.{} section: {e}", self.key),
        })
    }

    pub fn deserialize<T: serde::de::DeserializeOwned>(&self) -> Result<T, config::ConfigError> {
        self.extra.clone().try_deserialize()
    }
}

/// The contract every module's config section has to meet.
#[cfg(any(test, feature = "fakes"))]
pub mod testing {
    use std::fmt::Debug;

    use serde::de::DeserializeOwned;

    use super::*;

    /// The `modules.<key>` section built from dotted `overrides`, as env
    /// overrides would arrive.
    pub fn section(key: &ModuleKey, overrides: &[(&str, &str)]) -> ModuleConfig {
        let mut builder = config::Config::builder();
        for (k, v) in overrides {
            builder = builder.set_override(*k, *v).unwrap();
        }
        let section = builder
            .build()
            .unwrap()
            .get(&format!("modules.{key}"))
            .unwrap_or_default();
        ModuleConfig::new(key.clone(), section)
    }

    /// `misspelled` is a field name with a typo and any value; `base_yaml` is
    /// the text of `base.yaml`.
    pub fn check_contract<T: DeserializeOwned + PartialEq + Debug>(
        key: &ModuleKey,
        misspelled: (&str, &str),
        base_yaml: &str,
    ) {
        let defaults: T = section(key, &[]).parse().unwrap();

        let enabled: T = section(key, &[(&format!("modules.{key}.default_enabled"), "true")])
            .parse()
            .unwrap();
        assert_eq!(enabled, defaults, "default_enabled reached the module");

        let (field, value) = misspelled;
        let err = section(key, &[(&format!("modules.{key}.{field}"), value)])
            .parse::<T>()
            .unwrap_err()
            .to_string();
        assert!(err.contains("unknown field"), "{err}");
        assert!(err.contains(field), "{err}");

        let file = config::Config::builder()
            .add_source(config::File::from_str(base_yaml, config::FileFormat::Yaml))
            .build()
            .unwrap();
        let yaml_section: config::Value = file.get(&format!("modules.{key}")).unwrap();
        let from_yaml: T = yaml_section.try_deserialize().unwrap();
        assert_eq!(
            from_yaml, defaults,
            "base.yaml drifted from the code defaults"
        );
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
    fn parse_names_the_section_on_error() {
        let err = alpha(&[("alpha.demand", "many")])
            .parse::<Alpha>()
            .unwrap_err();
        assert_eq!(err.module.as_str(), "alpha");
        assert!(
            err.reason.starts_with("invalid modules.alpha section: "),
            "{}",
            err.reason
        );
    }

    #[test]
    fn the_contract_holds_for_a_well_formed_config() {
        let yaml = "modules:\n  alpha:\n    demand: 0\n";
        testing::check_contract::<Alpha>(&ModuleKey::new("alpha").unwrap(), ("demnd", "1"), yaml);
    }

    #[test]
    fn default_enabled_never_reaches_the_module() {
        let config: Alpha = alpha(&[("alpha.default_enabled", "true")])
            .deserialize()
            .unwrap();
        assert_eq!(config, Alpha { demand: 0 });
    }
}
