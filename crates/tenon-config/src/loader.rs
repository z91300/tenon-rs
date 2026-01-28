//! Configuration loader with layered config support
//! Priority: base.{ext} < {env}.{ext} < environment variables
//!
//! Supports YAML (default) and JSON configuration files.

use crate::types::Config;
use crate::validation::ConfigValidator;
use serde_json::Value;
use std::{env, fs, path::Path};
use tenon_core::error::{AppError, Result};

// Compile-time check: at least one config format must be enabled
#[cfg(not(any(feature = "yaml", feature = "json")))]
compile_error!("At least one of 'yaml' or 'json' features must be enabled for tenon-config");

/// Get the config file extension based on enabled features
#[cfg(feature = "yaml")]
const CONFIG_EXT: &str = "yaml";

#[cfg(all(feature = "json", not(feature = "yaml")))]
const CONFIG_EXT: &str = "json";

/// Load configuration with layered merging
/// Priority: base.{ext} < {env}.{ext} < environment variables
pub fn load_config() -> Result<Config> {
    load_config_from_dir("config")
}

/// Load configuration from a specific directory
pub fn load_config_from_dir(config_dir: &str) -> Result<Config> {
    // Load .env file if present
    dotenvy::dotenv().ok();

    let environment = env::var("TENON_ENV")
        .or_else(|_| env::var("RUST_ENV"))
        .unwrap_or_else(|_| "development".into());

    // Start with defaults
    let mut config_value = serde_json::to_value(Config::default())
        .map_err(|e| AppError::config(format!("failed to serialize default config: {}", e)))?;

    // Layer 1: base config file
    let base_path = format!("{}/base.{}", config_dir, CONFIG_EXT);
    if let Some(base) = load_config_file(&base_path)? {
        merge_json(&mut config_value, base);
    }

    // Layer 2: environment-specific config file
    let env_file = format!("{}/{}.{}", config_dir, environment, CONFIG_EXT);
    if let Some(env_config) = load_config_file(&env_file)? {
        merge_json(&mut config_value, env_config);
    }

    // Layer 3: environment variables (TENON__SERVER__PORT -> server.port)
    apply_env_overrides(&mut config_value);

    // Deserialize final config
    let mut config: Config = serde_json::from_value(config_value)
        .map_err(|e| AppError::config(format!("failed to deserialize config: {}", e)))?;
    config.server.environment = environment;

    // Validate configuration
    ConfigValidator::validate(&config)?;

    Ok(config)
}

/// Load a config file (YAML or JSON based on enabled features)
fn load_config_file(path: &str) -> Result<Option<Value>> {
    if !Path::new(path).exists() {
        tracing::debug!("Config file not found: {}", path);
        return Ok(None);
    }

    tracing::debug!("Loading config from: {}", path);

    let content = fs::read_to_string(path)
        .map_err(|e| AppError::config(format!("failed to read {}: {}", path, e)))?;

    if content.trim().is_empty() {
        return Ok(None);
    }

    parse_config_content(&content, path)
}

/// Parse config content based on file extension or enabled features
fn parse_config_content(content: &str, path: &str) -> Result<Option<Value>> {
    // Determine format from file extension
    let is_json = path.ends_with(".json");
    let is_yaml = path.ends_with(".yaml") || path.ends_with(".yml");

    #[cfg(all(feature = "yaml", feature = "json"))]
    {
        if is_json {
            return parse_json(content, path);
        }
        if is_yaml {
            return parse_yaml(content, path);
        }
        // Default to YAML if extension is unknown
        parse_yaml(content, path)
    }

    #[cfg(all(feature = "yaml", not(feature = "json")))]
    {
        let _ = is_json; // suppress unused warning
        let _ = is_yaml;
        parse_yaml(content, path)
    }

    #[cfg(all(feature = "json", not(feature = "yaml")))]
    {
        let _ = is_yaml; // suppress unused warning
        let _ = is_json;
        parse_json(content, path)
    }
}

#[cfg(feature = "yaml")]
fn parse_yaml(content: &str, path: &str) -> Result<Option<Value>> {
    let value: Value = serde_yaml::from_str(content)
        .map_err(|e| AppError::config(format!("failed to parse YAML {}: {}", path, e)))?;
    Ok(Some(value))
}

#[cfg(feature = "json")]
fn parse_json(content: &str, path: &str) -> Result<Option<Value>> {
    let value: Value = serde_json::from_str(content)
        .map_err(|e| AppError::config(format!("failed to parse JSON {}: {}", path, e)))?;
    Ok(Some(value))
}

/// Deep merge two JSON values (source into target)
fn merge_json(target: &mut Value, source: Value) {
    match (target, source) {
        (Value::Object(target), Value::Object(source)) => {
            for (key, value) in source {
                merge_json(target.entry(key).or_insert(Value::Null), value);
            }
        }
        (target, source) => *target = source,
    }
}

/// Apply environment variable overrides
/// TENON__SERVER__PORT=8080 -> server.port = 8080
fn apply_env_overrides(config: &mut Value) {
    for (key, value) in env::vars() {
        if let Some(path) = key.strip_prefix("TENON__") {
            let path_parts: Vec<&str> = path.split("__").collect();
            set_nested_value(config, &path_parts, &value);
        }
    }

    // Also support common env vars
    if let Ok(url) = env::var("DATABASE_URL") {
        set_nested_value(config, &["database", "url"], &url);
    }
    if let Ok(port) = env::var("PORT") {
        set_nested_value(config, &["server", "port"], &port);
    }
}

fn set_nested_value(config: &mut Value, path: &[&str], value: &str) {
    if path.is_empty() {
        return;
    }

    let mut current = config;
    for (i, key) in path.iter().enumerate() {
        let key_lower = key.to_lowercase();
        if i == path.len() - 1 {
            // Last key - set the value
            if let Value::Object(map) = current {
                let parsed = parse_env_value(value);
                map.insert(key_lower, parsed);
            }
        } else {
            // Navigate deeper
            if let Value::Object(map) = current {
                current = map.entry(&key_lower).or_insert(Value::Object(Default::default()));
            }
        }
    }
}

fn parse_env_value(value: &str) -> Value {
    // Try parsing as number
    if let Ok(n) = value.parse::<i64>() {
        return Value::Number(n.into());
    }
    if let Ok(n) = value.parse::<f64>() {
        if let Some(n) = serde_json::Number::from_f64(n) {
            return Value::Number(n);
        }
    }
    // Try parsing as bool
    match value.to_lowercase().as_str() {
        "true" => return Value::Bool(true),
        "false" => return Value::Bool(false),
        _ => {}
    }
    // Default to string
    Value::String(value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_json() {
        let mut base = serde_json::json!({
            "server": { "port": 3000, "host": "localhost" },
            "database": { "url": "sqlite::memory:" }
        });
        let overlay = serde_json::json!({
            "server": { "port": 8080 },
            "cache": { "backend": "redis" }
        });
        merge_json(&mut base, overlay);

        assert_eq!(base["server"]["port"], 8080);
        assert_eq!(base["server"]["host"], "localhost");
        assert_eq!(base["cache"]["backend"], "redis");
    }

    #[test]
    fn test_parse_env_value() {
        assert_eq!(parse_env_value("8080"), Value::Number(8080.into()));
        assert_eq!(parse_env_value("true"), Value::Bool(true));
        assert_eq!(parse_env_value("false"), Value::Bool(false));
        assert_eq!(parse_env_value("hello"), Value::String("hello".into()));
        assert_eq!(parse_env_value("3.14"), Value::Number(serde_json::Number::from_f64(3.14).unwrap()));
    }

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.server.port, 3000);
        assert_eq!(config.server.host, "0.0.0.0");
        assert!(config.settings.is_none());
        assert!(config.cache.is_none());
        assert!(config.mailer.is_none());
    }

    #[test]
    fn test_config_env_helpers() {
        let mut config = Config::default();
        config.server.environment = "development".into();
        assert!(config.is_dev());
        assert!(!config.is_prod());
        assert_eq!(config.env(), "development");

        config.server.environment = "production".into();
        assert!(!config.is_dev());
        assert!(config.is_prod());
    }

    #[test]
    fn test_set_nested_value() {
        let mut config = serde_json::json!({
            "server": { "port": 3000 }
        });
        set_nested_value(&mut config, &["server", "port"], "8080");
        assert_eq!(config["server"]["port"], 8080);

        set_nested_value(&mut config, &["database", "url"], "postgres://localhost");
        assert_eq!(config["database"]["url"], "postgres://localhost");
    }

    #[test]
    fn test_merge_json_deep() {
        let mut base = serde_json::json!({
            "a": { "b": { "c": 1, "d": 2 } }
        });
        let overlay = serde_json::json!({
            "a": { "b": { "c": 10, "e": 3 } }
        });
        merge_json(&mut base, overlay);

        assert_eq!(base["a"]["b"]["c"], 10);
        assert_eq!(base["a"]["b"]["d"], 2);
        assert_eq!(base["a"]["b"]["e"], 3);
    }
}
