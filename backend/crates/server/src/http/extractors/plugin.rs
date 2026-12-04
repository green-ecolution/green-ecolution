use std::sync::Arc;

use async_trait::async_trait;
use domain::{
    RepositoryError,
    plugin::{Plugin, PluginReader, PluginWriter},
};
use module_kit::ports::PluginKeyVerifier;

pub(crate) use module_kit::http::plugin::{PluginAuthenticator, PluginPrincipal};

use crate::{
    infra::plugin_key,
    service::{AuthError, ServiceError},
};

/// Checks plugin API keys against the stored hashes.
pub struct StoredPluginKeys {
    reader: Arc<dyn PluginReader>,
    writer: Arc<dyn PluginWriter>,
    enabled: bool,
}

impl StoredPluginKeys {
    pub fn new(
        reader: Arc<dyn PluginReader>,
        writer: Arc<dyn PluginWriter>,
        enabled: bool,
    ) -> Self {
        Self {
            reader,
            writer,
            enabled,
        }
    }
}

#[async_trait]
impl PluginKeyVerifier for StoredPluginKeys {
    fn enabled(&self) -> bool {
        self.enabled
    }

    async fn authenticate(&self, raw_key: &str) -> Result<Plugin, ServiceError> {
        let (id, secret) = plugin_key::parse_key(raw_key).ok_or(AuthError::PluginKeyInvalid)?;
        // Only `NotFound` means "this key names no plugin". Every other
        // repository failure (a dead pool, `Internal`, `DataIntegrity`, ...) is
        // a real infrastructure problem and must surface as its own 5xx and get
        // logged, not disappear behind an unauthenticated-looking 401.
        let plugin = match self.reader.by_id(domain::Id::new(id)).await {
            Ok(plugin) => plugin,
            Err(RepositoryError::NotFound) => return Err(AuthError::PluginKeyInvalid.into()),
            Err(e) => return Err(e.into()),
        };

        let stored = plugin.key_hash().ok_or(AuthError::PluginKeyInvalid)?;
        if !constant_time_eq(stored.as_str(), plugin_key::hash_secret(&secret).as_str()) {
            return Err(AuthError::PluginKeyInvalid.into());
        }
        if !plugin.enabled() {
            return Err(AuthError::PluginDisabled.into());
        }

        // Every authenticated request is a sign of life, which is why there is
        // no separate heartbeat endpoint. A failed write must not fail the
        // request itself.
        let _ = self.writer.touch_last_seen(plugin.id).await;

        Ok(plugin)
    }
}

/// Runs in constant time so a timing side channel cannot leak how much of a
/// guessed key matched the stored hash.
fn constant_time_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[cfg(test)]
mod tests {
    use super::constant_time_eq;

    #[test]
    fn equal_strings_match() {
        assert!(constant_time_eq("abc123", "abc123"));
    }

    #[test]
    fn different_strings_do_not_match() {
        assert!(!constant_time_eq("abc123", "abc124"));
    }

    #[test]
    fn different_lengths_do_not_match() {
        assert!(!constant_time_eq("abc", "abc123"));
    }

    #[test]
    fn empty_never_matches_a_hash() {
        assert!(!constant_time_eq("", "abc123"));
    }
}
