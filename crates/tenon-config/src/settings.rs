//! Settings helper for accessing custom configuration values

use serde::de::DeserializeOwned;
use serde_json::Value;
use tenon_core::error::{AppError, Result};

use crate::Config;

/// Extension trait for accessing settings with dot-notation paths
pub trait SettingsExt {
    /// Get a setting value by dot-notation path (e.g., "stripe.api_key")
    fn get_setting<T: DeserializeOwned>(&self, path: &str) -> Result<T>;

    /// Get a setting value or return default if not found
    fn get_setting_or<T: DeserializeOwned>(&self, path: &str, default: T) -> T;

    /// Check if a setting exists
    fn has_setting(&self, path: &str) -> bool;
}

/// Navigate to a nested value using dot-notation path
fn get_value_by_path<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    let mut current = value;
    for key in path.split('.') {
        current = current.get(key)?;
    }
    Some(current)
}

impl SettingsExt for Option<Value> {
    fn get_setting<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let settings = self
            .as_ref()
            .ok_or_else(|| AppError::config("settings not configured"))?;

        let value = get_value_by_path(settings, path)
            .ok_or_else(|| AppError::config(format!("setting '{}' not found", path)))?;

        serde_json::from_value(value.clone())
            .map_err(|e| AppError::config(format!("failed to deserialize '{}': {}", path, e)))
    }

    fn get_setting_or<T: DeserializeOwned>(&self, path: &str, default: T) -> T {
        self.get_setting(path).unwrap_or(default)
    }

    fn has_setting(&self, path: &str) -> bool {
        self.as_ref()
            .and_then(|s| get_value_by_path(s, path))
            .is_some()
    }
}

impl SettingsExt for Config {
    fn get_setting<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.settings.get_setting(path)
    }

    fn get_setting_or<T: DeserializeOwned>(&self, path: &str, default: T) -> T {
        self.settings.get_setting_or(path, default)
    }

    fn has_setting(&self, path: &str) -> bool {
        self.settings.has_setting(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_get_setting_simple() {
        let settings: Option<Value> = Some(json!({
            "api_key": "test_key"
        }));
        let key: String = settings.get_setting("api_key").unwrap();
        assert_eq!(key, "test_key");
    }

    #[test]
    fn test_get_setting_nested() {
        let settings: Option<Value> = Some(json!({
            "stripe": {
                "api_key": "sk_test_xxx",
                "webhook_secret": "whsec_xxx"
            }
        }));
        let key: String = settings.get_setting("stripe.api_key").unwrap();
        assert_eq!(key, "sk_test_xxx");
    }

    #[test]
    fn test_get_setting_or_default() {
        let settings: Option<Value> = Some(json!({}));
        let val: i32 = settings.get_setting_or("missing.key", 42);
        assert_eq!(val, 42);
    }

    #[test]
    fn test_has_setting() {
        let settings: Option<Value> = Some(json!({
            "feature": { "enabled": true }
        }));
        assert!(settings.has_setting("feature.enabled"));
        assert!(!settings.has_setting("feature.missing"));
    }

    #[test]
    fn test_config_get_setting() {
        let mut config = Config::default();
        config.settings = Some(json!({
            "api": { "key": "test123" }
        }));
        
        let key: String = config.get_setting("api.key").unwrap();
        assert_eq!(key, "test123");
        assert!(config.has_setting("api.key"));
        assert!(!config.has_setting("api.missing"));
    }
}
