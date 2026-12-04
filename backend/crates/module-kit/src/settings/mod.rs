//! Settings a module declares as typed fields. The core stores, inherits and
//! records them; the module only names each field, its range and its default.

pub mod resolve;

use std::collections::HashMap;

use async_trait::async_trait;
use domain::{Id, RepositoryError, organization::Organization, shared::error::ValidationError};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

pub use resolve::{FieldResolution, StoredLevel, resolve, settle};

mod sealed {
    pub trait Sealed {}
    impl Sealed for f64 {}
    impl Sealed for i64 {}
}

/// The JSON shape a setting travels and is stored in.
pub trait SettingWire:
    Copy + Serialize + DeserializeOwned + Send + Sync + 'static + sealed::Sealed
{
}
impl SettingWire for f64 {}
impl SettingWire for i64 {}

/// One declared field. Built from function pointers rather than a trait on `T`,
/// because the value objects live in module domain crates where a trait of
/// this crate could not be implemented (orphan rule).
pub struct Setting<T, W: SettingWire> {
    key: &'static str,
    unit: &'static str,
    decode: fn(W) -> Result<T, ValidationError>,
    encode: fn(&T) -> W,
}

impl<T, W: SettingWire> Clone for Setting<T, W> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T, W: SettingWire> Copy for Setting<T, W> {}

impl<T, W: SettingWire> Setting<T, W> {
    pub const fn new(
        key: &'static str,
        unit: &'static str,
        decode: fn(W) -> Result<T, ValidationError>,
        encode: fn(&T) -> W,
    ) -> Self {
        Self {
            key,
            unit,
            decode,
            encode,
        }
    }

    pub fn key(&self) -> &'static str {
        self.key
    }

    pub fn unit(&self) -> &'static str {
        self.unit
    }

    fn decode_json(&self, raw: &Value) -> Result<T, ValidationError> {
        let wire: W =
            serde_json::from_value(raw.clone()).map_err(|e| ValidationError::InvalidFormat {
                field: self.key,
                reason: e.to_string(),
            })?;
        (self.decode)(wire)
    }

    pub fn encode(&self, value: &T) -> W {
        (self.encode)(value)
    }

    fn encode_json(&self, value: &T) -> Value {
        // f64 and i64 always serialize; a NaN becomes null, which no decode accepts.
        serde_json::to_value((self.encode)(value)).unwrap_or(Value::Null)
    }
}

type Normalize = Box<dyn Fn(&Value) -> Result<Value, ValidationError> + Send + Sync>;

pub struct DeclaredField {
    pub key: &'static str,
    pub unit: &'static str,
    pub default: Value,
    normalize: Normalize,
}

impl std::fmt::Debug for DeclaredField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeclaredField")
            .field("key", &self.key)
            .field("unit", &self.unit)
            .field("default", &self.default)
            .finish_non_exhaustive()
    }
}

impl DeclaredField {
    /// Checks a raw value against the field and re-encodes it, so `80` and
    /// `80.0` compare equal for a number field.
    pub fn normalize(&self, raw: &Value) -> Result<Value, ValidationError> {
        (self.normalize)(raw)
    }
}

#[derive(Debug, Default)]
pub struct SettingsDeclaration {
    fields: Vec<DeclaredField>,
}

impl SettingsDeclaration {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn field<T: 'static, W: SettingWire>(
        mut self,
        setting: Setting<T, W>,
        default: T,
    ) -> Result<Self, ValidationError> {
        if self.get(setting.key).is_some() {
            return Err(ValidationError::InvalidFormat {
                field: setting.key,
                reason: format!("setting `{}` is declared twice", setting.key),
            });
        }
        self.fields.push(DeclaredField {
            key: setting.key,
            unit: setting.unit,
            default: setting.encode_json(&default),
            normalize: Box::new(move |raw| {
                setting
                    .decode_json(raw)
                    .map(|value| setting.encode_json(&value))
            }),
        });
        Ok(self)
    }

    pub fn fields(&self) -> &[DeclaredField] {
        &self.fields
    }

    pub fn get(&self, key: &str) -> Option<&DeclaredField> {
        self.fields.iter().find(|f| f.key == key)
    }

    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }
}

/// The values in force for one organization.
#[derive(Debug, Clone, Default)]
pub struct ResolvedSettings {
    values: HashMap<&'static str, Value>,
}

impl From<Vec<FieldResolution>> for ResolvedSettings {
    fn from(fields: Vec<FieldResolution>) -> Self {
        Self {
            values: fields.into_iter().map(|f| (f.key, f.value)).collect(),
        }
    }
}

impl ResolvedSettings {
    pub fn get<T, W: SettingWire>(&self, setting: &Setting<T, W>) -> Result<T, RepositoryError> {
        let raw = self.values.get(setting.key).ok_or_else(|| {
            RepositoryError::DataIntegrity(format!("setting `{}` is not declared", setting.key))
        })?;
        Ok(setting.decode_json(raw)?)
    }
}

/// A module's own settings, resolved down the organization tree.
#[async_trait]
pub trait ModuleSettingsReader: Send + Sync {
    async fn resolve(&self, org: Id<Organization>) -> Result<ResolvedSettings, RepositoryError>;
}
