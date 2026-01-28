//! Comprehensive tests for tenon-config module

#[cfg(test)]
mod types_tests {
    use crate::types::*;
    use serde_json::json;

    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert_eq!(config.server.port, 3000);
        assert_eq!(config.server.host, "0.0.0.0");
        assert_eq!(config.server.environment, "development");
        assert!(config.is_dev());
        assert!(!config.is_prod());
        assert!(!config.is_test());
    }

    #[test]
    fn test_config_environment_checks() {
        let mut config = Config::default();
        
        config.server.environment = "production".to_string();
        assert!(config.is_prod());
        assert!(!config.is_dev());
        
        config.server.environment = "test".to_string();
        assert!(config.is_test());
        assert!(!config.is_prod());
    }

    #[test]
    fn test_server_config_default() {
        let server = ServerConfig::default();
        assert_eq!(server.environment, "development");
        assert_eq!(server.host, "0.0.0.0");
        assert_eq!(server.port, 3000);
    }

    #[test]
    fn test_database_config_default() {
        let db = DatabaseConfig::default();
        assert_eq!(db.url, "sqlite::memory:");
        assert_eq!(db.max_connections, 10);
        assert_eq!(db.min_connections, 1);
        assert_eq!(db.connect_timeout_sec, 8);
        assert_eq!(db.idle_timeout_sec, 8);
        assert!(!db.enable_logging);
    }

    #[test]
    fn test_logger_config_default() {
        let logger = LoggerConfig::default();
        assert!(logger.enable);
        assert_eq!(logger.level, "info");
        assert_eq!(logger.format, "compact");
        assert!(!logger.pretty_backtrace);
    }

    #[test]
    fn test_cache_config_default() {
        let cache = CacheConfig::default();
        assert_eq!(cache.backend, "memory");
        assert!(cache.url.is_none());
        assert_eq!(cache.ttl_sec, 3600);
    }

    #[test]
    fn test_queue_config_default() {
        let queue = QueueConfig::default();
        assert_eq!(queue.backend, "memory");
        assert!(queue.url.is_none());
    }

    #[test]
    fn test_jwt_config_default() {
        let jwt = JwtConfig::default();
        assert!(jwt.secret.is_empty());
        assert_eq!(jwt.access_token_expiration_sec, 3600);
        assert_eq!(jwt.refresh_token_expiration_sec, 604800);
        assert!(jwt.issuer.is_none());
        assert!(jwt.audience.is_none());
    }

    #[test]
    fn test_session_config_default() {
        let session = SessionConfig::default();
        assert!(session.secret.is_empty());
        assert_eq!(session.cookie_name, "tenon_session");
        assert_eq!(session.max_age_sec, 86400);
        assert!(session.secure);
        assert!(session.http_only);
        assert_eq!(session.same_site, "lax");
    }

    #[test]
    fn test_workers_config_default() {
        let workers = WorkersConfig::default();
        assert_eq!(workers.mode, "async");
        assert_eq!(workers.max_retries, 3);
        assert_eq!(workers.retry_delay_sec, 5);
        assert_eq!(workers.concurrency, 4);
    }

    #[test]
    fn test_smtp_config_default() {
        let smtp = SmtpConfig::default();
        assert_eq!(smtp.host, "localhost");
        assert_eq!(smtp.port, 587);
        assert!(!smtp.secure);
        assert!(smtp.starttls);
        assert!(smtp.user.is_none());
        assert!(smtp.password.is_none());
    }

    #[test]
    fn test_scheduler_config_default() {
        let scheduler = SchedulerConfig::default();
        assert!(scheduler.enable);
        assert_eq!(scheduler.timezone, "UTC");
    }

    #[test]
    fn test_middleware_configs_default() {
        let limit = LimitPayloadConfig::default();
        assert!(limit.enable);
        assert_eq!(limit.max_size, "2mb");

        let cors = CorsConfig::default();
        assert!(cors.enable);
        assert_eq!(cors.allow_origins, vec!["*"]);
        assert!(!cors.allow_credentials);

        let timeout = TimeoutConfig::default();
        assert!(timeout.enable);
        assert_eq!(timeout.duration_sec, 30);

        let request_id = RequestIdConfig::default();
        assert!(request_id.enable);
        assert_eq!(request_id.header_name, "X-Request-Id");

        let secure = SecureHeadersConfig::default();
        assert!(secure.enable);
        assert_eq!(secure.x_frame_options, "DENY");
    }

    #[test]
    fn test_config_serialization() {
        let config = Config::default();
        let json = serde_json::to_string(&config).unwrap();
        let parsed: Config = serde_json::from_str(&json).unwrap();
        
        assert_eq!(config.server.port, parsed.server.port);
        assert_eq!(config.database.url, parsed.database.url);
    }

    #[test]
    fn test_config_deserialization_from_json() {
        let json = json!({
            "server": {
                "port": 8080,
                "host": "127.0.0.1",
                "environment": "test"
            },
            "database": {
                "url": "postgres://localhost/test"
            }
        });

        let config: Config = serde_json::from_value(json).unwrap();
        assert_eq!(config.server.port, 8080);
        assert_eq!(config.server.host, "127.0.0.1");
        assert!(config.is_test());
        assert_eq!(config.database.url, "postgres://localhost/test");
    }

    #[test]
    fn test_config_partial_deserialization() {
        // Only server config provided, others should use defaults
        let json = json!({
            "server": {
                "port": 9000
            }
        });

        let config: Config = serde_json::from_value(json).unwrap();
        assert_eq!(config.server.port, 9000);
        assert_eq!(config.server.host, "0.0.0.0"); // default
        assert_eq!(config.database.max_connections, 10); // default
    }
}

#[cfg(test)]
mod validation_tests {
    use crate::types::*;
    use crate::validation::ConfigValidator;

    #[test]
    fn test_valid_default_config() {
        let config = Config::default();
        assert!(ConfigValidator::validate(&config).is_ok());
    }

    #[test]
    fn test_invalid_port_zero() {
        let mut config = Config::default();
        config.server.port = 0;
        
        let result = ConfigValidator::validate(&config);
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("port"));
    }

    #[test]
    fn test_invalid_empty_host() {
        let mut config = Config::default();
        config.server.host = String::new();
        
        let result = ConfigValidator::validate(&config);
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("host"));
    }

    #[test]
    fn test_invalid_empty_database_url() {
        let mut config = Config::default();
        config.database.url = String::new();
        
        let result = ConfigValidator::validate(&config);
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("database URL"));
    }

    #[test]
    fn test_invalid_max_connections_zero() {
        let mut config = Config::default();
        config.database.max_connections = 0;
        
        let result = ConfigValidator::validate(&config);
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("max_connections"));
    }

    #[test]
    fn test_invalid_min_exceeds_max_connections() {
        let mut config = Config::default();
        config.database.min_connections = 20;
        config.database.max_connections = 10;
        
        let result = ConfigValidator::validate(&config);
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("min_connections"));
    }

    #[test]
    fn test_valid_connections() {
        let mut config = Config::default();
        config.database.min_connections = 5;
        config.database.max_connections = 20;
        
        assert!(ConfigValidator::validate(&config).is_ok());
    }

    #[test]
    fn test_jwt_short_secret() {
        let mut config = Config::default();
        config.auth = Some(AuthConfig {
            jwt: Some(JwtConfig {
                secret: "short".to_string(),
                ..Default::default()
            }),
            session: None,
        });
        
        let result = ConfigValidator::validate(&config);
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("32 characters"));
    }

    #[test]
    fn test_jwt_valid_secret() {
        let mut config = Config::default();
        config.auth = Some(AuthConfig {
            jwt: Some(JwtConfig {
                secret: "this-is-a-very-long-secret-key-that-is-at-least-32-chars".to_string(),
                ..Default::default()
            }),
            session: None,
        });
        
        assert!(ConfigValidator::validate(&config).is_ok());
    }

    #[test]
    fn test_jwt_empty_secret_dev() {
        let mut config = Config::default();
        config.server.environment = "development".to_string();
        config.auth = Some(AuthConfig {
            jwt: Some(JwtConfig {
                secret: String::new(),
                ..Default::default()
            }),
            session: None,
        });
        
        // Empty secret allowed in development
        assert!(ConfigValidator::validate(&config).is_ok());
    }

    #[test]
    fn test_jwt_empty_secret_prod() {
        let mut config = Config::default();
        config.server.environment = "production".to_string();
        config.auth = Some(AuthConfig {
            jwt: Some(JwtConfig {
                secret: String::new(),
                ..Default::default()
            }),
            session: None,
        });
        
        let result = ConfigValidator::validate(&config);
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("production"));
    }

    #[test]
    fn test_mailer_empty_from() {
        let mut config = Config::default();
        config.mailer = Some(MailerConfig {
            stub: true,
            from: String::new(),
            smtp: None,
        });
        
        let result = ConfigValidator::validate(&config);
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("from"));
    }

    #[test]
    fn test_mailer_no_smtp_when_not_stub() {
        let mut config = Config::default();
        config.mailer = Some(MailerConfig {
            stub: false,
            from: "test@example.com".to_string(),
            smtp: None,
        });
        
        let result = ConfigValidator::validate(&config);
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("SMTP"));
    }

    #[test]
    fn test_mailer_valid_stub() {
        let mut config = Config::default();
        config.mailer = Some(MailerConfig {
            stub: true,
            from: "test@example.com".to_string(),
            smtp: None,
        });
        
        assert!(ConfigValidator::validate(&config).is_ok());
    }

    #[test]
    fn test_storage_local_no_path() {
        let mut config = Config::default();
        config.storage = Some(StorageConfig {
            backend: "local".to_string(),
            path: None,
            bucket: None,
            region: None,
            endpoint: None,
        });
        
        let result = ConfigValidator::validate(&config);
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("path"));
    }

    #[test]
    fn test_storage_local_valid() {
        let mut config = Config::default();
        config.storage = Some(StorageConfig {
            backend: "local".to_string(),
            path: Some("./uploads".to_string()),
            bucket: None,
            region: None,
            endpoint: None,
        });
        
        assert!(ConfigValidator::validate(&config).is_ok());
    }

    #[test]
    fn test_storage_s3_no_bucket() {
        let mut config = Config::default();
        config.storage = Some(StorageConfig {
            backend: "s3".to_string(),
            path: None,
            bucket: None,
            region: None,
            endpoint: None,
        });
        
        let result = ConfigValidator::validate(&config);
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("bucket"));
    }

    #[test]
    fn test_storage_s3_valid() {
        let mut config = Config::default();
        config.storage = Some(StorageConfig {
            backend: "s3".to_string(),
            path: None,
            bucket: Some("my-bucket".to_string()),
            region: Some("us-east-1".to_string()),
            endpoint: None,
        });
        
        assert!(ConfigValidator::validate(&config).is_ok());
    }

    #[test]
    fn test_workers_zero_concurrency() {
        let mut config = Config::default();
        config.workers.concurrency = 0;
        
        let result = ConfigValidator::validate(&config);
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("concurrency"));
    }

    #[test]
    fn test_multiple_validation_errors() {
        let mut config = Config::default();
        config.server.port = 0;
        config.server.host = String::new();
        config.database.url = String::new();
        
        let result = ConfigValidator::validate(&config);
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        // Should contain all errors
        assert!(err.contains("port"));
        assert!(err.contains("host"));
        assert!(err.contains("database"));
    }

    // Size parsing tests
    #[test]
    fn test_parse_size_bytes() {
        assert_eq!(ConfigValidator::parse_size("100").unwrap(), 100);
        assert_eq!(ConfigValidator::parse_size("100b").unwrap(), 100);
        assert_eq!(ConfigValidator::parse_size("100B").unwrap(), 100);
    }

    #[test]
    fn test_parse_size_kilobytes() {
        assert_eq!(ConfigValidator::parse_size("1kb").unwrap(), 1024);
        assert_eq!(ConfigValidator::parse_size("1KB").unwrap(), 1024);
        assert_eq!(ConfigValidator::parse_size("10kb").unwrap(), 10 * 1024);
    }

    #[test]
    fn test_parse_size_megabytes() {
        assert_eq!(ConfigValidator::parse_size("1mb").unwrap(), 1024 * 1024);
        assert_eq!(ConfigValidator::parse_size("1MB").unwrap(), 1024 * 1024);
        assert_eq!(ConfigValidator::parse_size("5mb").unwrap(), 5 * 1024 * 1024);
    }

    #[test]
    fn test_parse_size_gigabytes() {
        assert_eq!(ConfigValidator::parse_size("1gb").unwrap(), 1024 * 1024 * 1024);
        assert_eq!(ConfigValidator::parse_size("2GB").unwrap(), 2 * 1024 * 1024 * 1024);
    }

    #[test]
    fn test_parse_size_with_whitespace() {
        assert_eq!(ConfigValidator::parse_size(" 1mb ").unwrap(), 1024 * 1024);
        assert_eq!(ConfigValidator::parse_size("  100  ").unwrap(), 100);
    }

    #[test]
    fn test_parse_size_invalid() {
        assert!(ConfigValidator::parse_size("invalid").is_err());
        assert!(ConfigValidator::parse_size("abc").is_err());
        assert!(ConfigValidator::parse_size("1.5mb").is_err());
    }
}

#[cfg(test)]
mod settings_tests {
    use crate::types::Config;
    use crate::settings::SettingsExt;
    use serde_json::json;

    #[test]
    fn test_get_setting_string() {
        let mut config = Config::default();
        config.settings = Some(json!({
            "api_key": "my_secret_key"
        }));
        
        let key: String = config.get_setting("api_key").unwrap();
        assert_eq!(key, "my_secret_key");
    }

    #[test]
    fn test_get_setting_number() {
        let mut config = Config::default();
        config.settings = Some(json!({
            "retry_count": 5
        }));
        
        let count: i32 = config.get_setting("retry_count").unwrap();
        assert_eq!(count, 5);
    }

    #[test]
    fn test_get_setting_bool() {
        let mut config = Config::default();
        config.settings = Some(json!({
            "feature_enabled": true
        }));
        
        let enabled: bool = config.get_setting("feature_enabled").unwrap();
        assert!(enabled);
    }

    #[test]
    fn test_get_setting_nested() {
        let mut config = Config::default();
        config.settings = Some(json!({
            "services": {
                "stripe": {
                    "api_key": "sk_test_xxx",
                    "enabled": true
                }
            }
        }));
        
        let key: String = config.get_setting("services.stripe.api_key").unwrap();
        assert_eq!(key, "sk_test_xxx");
        
        let enabled: bool = config.get_setting("services.stripe.enabled").unwrap();
        assert!(enabled);
    }

    #[test]
    fn test_get_setting_deeply_nested() {
        let mut config = Config::default();
        config.settings = Some(json!({
            "a": {
                "b": {
                    "c": {
                        "d": "deep_value"
                    }
                }
            }
        }));
        
        let value: String = config.get_setting("a.b.c.d").unwrap();
        assert_eq!(value, "deep_value");
    }

    #[test]
    fn test_get_setting_array() {
        let mut config = Config::default();
        config.settings = Some(json!({
            "allowed_origins": ["http://localhost", "https://example.com"]
        }));
        
        let origins: Vec<String> = config.get_setting("allowed_origins").unwrap();
        assert_eq!(origins.len(), 2);
        assert_eq!(origins[0], "http://localhost");
    }

    #[test]
    fn test_get_setting_not_found() {
        let mut config = Config::default();
        config.settings = Some(json!({}));
        
        let result: Result<String, _> = config.get_setting("missing_key");
        assert!(result.is_err());
    }

    #[test]
    fn test_get_setting_no_settings() {
        let config = Config::default();
        
        let result: Result<String, _> = config.get_setting("any_key");
        assert!(result.is_err());
    }

    #[test]
    fn test_get_setting_or_default() {
        let mut config = Config::default();
        config.settings = Some(json!({
            "existing": "value"
        }));
        
        let existing: String = config.get_setting_or("existing", "default".to_string());
        assert_eq!(existing, "value");
        
        let missing: String = config.get_setting_or("missing", "default".to_string());
        assert_eq!(missing, "default");
    }

    #[test]
    fn test_get_setting_or_default_number() {
        let config = Config::default();
        
        let value: i32 = config.get_setting_or("missing", 42);
        assert_eq!(value, 42);
    }

    #[test]
    fn test_has_setting() {
        let mut config = Config::default();
        config.settings = Some(json!({
            "feature": {
                "enabled": true
            }
        }));
        
        assert!(config.has_setting("feature"));
        assert!(config.has_setting("feature.enabled"));
        assert!(!config.has_setting("feature.missing"));
        assert!(!config.has_setting("other"));
    }

    #[test]
    fn test_has_setting_no_settings() {
        let config = Config::default();
        
        assert!(!config.has_setting("any"));
    }

    #[test]
    fn test_get_setting_type_mismatch() {
        let mut config = Config::default();
        config.settings = Some(json!({
            "string_value": "not a number"
        }));
        
        let result: Result<i32, _> = config.get_setting("string_value");
        assert!(result.is_err());
    }

    #[test]
    fn test_get_setting_struct() {
        use serde::{Deserialize, Serialize};
        
        #[derive(Debug, Deserialize, Serialize, PartialEq)]
        struct ServiceConfig {
            api_key: String,
            timeout: u32,
        }
        
        let mut config = Config::default();
        config.settings = Some(json!({
            "my_service": {
                "api_key": "key123",
                "timeout": 30
            }
        }));
        
        let service: ServiceConfig = config.get_setting("my_service").unwrap();
        assert_eq!(service.api_key, "key123");
        assert_eq!(service.timeout, 30);
    }
}

#[cfg(test)]
mod loader_tests {
    use crate::types::Config;
    use std::env;
    
    #[test]
    fn test_env_override_format() {
        // Test that we understand the expected env var format
        // TENON_SERVER__PORT should override server.port
        // Note: env::set_var is unsafe in recent Rust, so we just test reading
        let _result = env::var("TENON_TEST_VAR");
        // If set, it would be accessible
    }

    #[test]
    fn test_config_yaml_parsing() {
        let yaml = r#"
server:
  host: "127.0.0.1"
  port: 8080
  environment: test

database:
  url: "postgres://localhost/test"
  max_connections: 20
"#;
        
        let config: Config = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(config.server.host, "127.0.0.1");
        assert_eq!(config.server.port, 8080);
        assert_eq!(config.database.url, "postgres://localhost/test");
        assert_eq!(config.database.max_connections, 20);
    }

    #[test]
    fn test_config_yaml_with_defaults() {
        let yaml = r#"
server:
  port: 9000
"#;
        
        let config: Config = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(config.server.port, 9000);
        assert_eq!(config.server.host, "0.0.0.0"); // default
        assert_eq!(config.database.max_connections, 10); // default
    }

    #[test]
    fn test_config_yaml_with_cache() {
        let yaml = r#"
cache:
  backend: redis
  url: "redis://localhost:6379"
  ttl_sec: 7200
"#;
        
        let config: Config = serde_yaml::from_str(yaml).unwrap();
        let cache = config.cache.unwrap();
        assert_eq!(cache.backend, "redis");
        assert_eq!(cache.url.unwrap(), "redis://localhost:6379");
        assert_eq!(cache.ttl_sec, 7200);
    }

    #[test]
    fn test_config_yaml_with_auth() {
        let yaml = r#"
auth:
  jwt:
    secret: "super-secret-key-that-is-long-enough"
    access_token_expiration_sec: 1800
    refresh_token_expiration_sec: 86400
"#;
        
        let config: Config = serde_yaml::from_str(yaml).unwrap();
        let auth = config.auth.unwrap();
        let jwt = auth.jwt.unwrap();
        assert_eq!(jwt.secret, "super-secret-key-that-is-long-enough");
        assert_eq!(jwt.access_token_expiration_sec, 1800);
    }

    #[test]
    fn test_config_yaml_with_storage() {
        let yaml = r#"
storage:
  backend: s3
  bucket: my-bucket
  region: us-west-2
"#;
        
        let config: Config = serde_yaml::from_str(yaml).unwrap();
        let storage = config.storage.unwrap();
        assert_eq!(storage.backend, "s3");
        assert_eq!(storage.bucket.unwrap(), "my-bucket");
        assert_eq!(storage.region.unwrap(), "us-west-2");
    }

    #[test]
    fn test_config_yaml_with_middlewares() {
        let yaml = r#"
middlewares:
  cors:
    enable: true
    allow_origins:
      - "http://localhost:3000"
      - "https://example.com"
  timeout:
    enable: true
    duration_sec: 60
"#;
        
        let config: Config = serde_yaml::from_str(yaml).unwrap();
        let cors = config.middlewares.cors.unwrap();
        assert!(cors.enable);
        assert_eq!(cors.allow_origins.len(), 2);
        
        let timeout = config.middlewares.timeout.unwrap();
        assert!(timeout.enable);
        assert_eq!(timeout.duration_sec, 60);
    }

    #[test]
    fn test_config_yaml_full() {
        let yaml = r#"
server:
  environment: production
  host: "0.0.0.0"
  port: 80

database:
  url: "postgres://user:pass@db:5432/app"
  max_connections: 50
  min_connections: 5

logger:
  level: warn
  format: json

cache:
  backend: redis
  url: "redis://cache:6379"

workers:
  concurrency: 8
  max_retries: 5

settings:
  stripe:
    api_key: "sk_live_xxx"
"#;
        
        let config: Config = serde_yaml::from_str(yaml).unwrap();
        
        // Server
        assert!(config.is_prod());
        assert_eq!(config.server.port, 80);
        
        // Database
        assert_eq!(config.database.max_connections, 50);
        
        // Logger
        assert_eq!(config.logger.level, "warn");
        assert_eq!(config.logger.format, "json");
        
        // Cache
        let cache = config.cache.as_ref().unwrap();
        assert_eq!(cache.backend, "redis");
        
        // Workers
        assert_eq!(config.workers.concurrency, 8);
        
        // Settings
        use crate::settings::SettingsExt;
        let api_key: String = config.get_setting("stripe.api_key").unwrap();
        assert_eq!(api_key, "sk_live_xxx");
    }
}
