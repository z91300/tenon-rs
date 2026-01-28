//! Configuration type definitions

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Main application configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub logger: LoggerConfig,
    pub cache: Option<CacheConfig>,
    pub queue: Option<QueueConfig>,
    pub auth: Option<AuthConfig>,
    pub workers: WorkersConfig,
    pub mailer: Option<MailerConfig>,
    pub storage: Option<StorageConfig>,
    pub scheduler: Option<SchedulerConfig>,
    pub middlewares: MiddlewareConfig,
    /// User-defined settings (accessed via get_setting)
    pub settings: Option<Value>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: ServerConfig::default(),
            database: DatabaseConfig::default(),
            logger: LoggerConfig::default(),
            cache: None,
            queue: None,
            auth: None,
            workers: WorkersConfig::default(),
            mailer: None,
            storage: None,
            scheduler: None,
            middlewares: MiddlewareConfig::default(),
            settings: None,
        }
    }
}

impl Config {
    /// Get current environment name
    pub fn env(&self) -> &str {
        &self.server.environment
    }

    /// Check if running in development
    pub fn is_dev(&self) -> bool {
        self.server.environment == "development"
    }

    /// Check if running in production
    pub fn is_prod(&self) -> bool {
        self.server.environment == "production"
    }

    /// Check if running in test mode
    pub fn is_test(&self) -> bool {
        self.server.environment == "test"
    }
}

/// Server configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ServerConfig {
    pub environment: String,
    pub host: String,
    pub port: u16,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            environment: "development".into(),
            host: "0.0.0.0".into(),
            port: 3000,
        }
    }
}

/// Database configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub connect_timeout_sec: u64,
    pub idle_timeout_sec: u64,
    pub enable_logging: bool,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            url: "sqlite::memory:".into(),
            max_connections: 10,
            min_connections: 1,
            connect_timeout_sec: 8,
            idle_timeout_sec: 8,
            enable_logging: false,
        }
    }
}

/// Logger configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct LoggerConfig {
    pub enable: bool,
    pub level: String,
    pub format: String,
    pub pretty_backtrace: bool,
}

impl Default for LoggerConfig {
    fn default() -> Self {
        Self {
            enable: true,
            level: "info".into(),
            format: "compact".into(),
            pretty_backtrace: false,
        }
    }
}

/// Cache configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct CacheConfig {
    pub backend: String,
    pub url: Option<String>,
    pub ttl_sec: u64,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            backend: "memory".into(),
            url: None,
            ttl_sec: 3600,
        }
    }
}

/// Queue configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct QueueConfig {
    pub backend: String,
    pub url: Option<String>,
}

impl Default for QueueConfig {
    fn default() -> Self {
        Self {
            backend: "memory".into(),
            url: None,
        }
    }
}

/// Authentication configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AuthConfig {
    pub jwt: Option<JwtConfig>,
    pub session: Option<SessionConfig>,
}

/// JWT configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct JwtConfig {
    pub secret: String,
    pub access_token_expiration_sec: u64,
    pub refresh_token_expiration_sec: u64,
    pub issuer: Option<String>,
    pub audience: Option<String>,
}

impl Default for JwtConfig {
    fn default() -> Self {
        Self {
            secret: String::new(),
            access_token_expiration_sec: 3600,      // 1 hour
            refresh_token_expiration_sec: 604800,   // 7 days
            issuer: None,
            audience: None,
        }
    }
}

/// Session configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SessionConfig {
    pub secret: String,
    pub cookie_name: String,
    pub max_age_sec: u64,
    pub secure: bool,
    pub http_only: bool,
    pub same_site: String,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            secret: String::new(),
            cookie_name: "tenon_session".into(),
            max_age_sec: 86400, // 24 hours
            secure: true,
            http_only: true,
            same_site: "lax".into(),
        }
    }
}

/// Workers configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct WorkersConfig {
    pub mode: String,
    pub max_retries: u32,
    pub retry_delay_sec: u64,
    pub concurrency: usize,
}

impl Default for WorkersConfig {
    fn default() -> Self {
        Self {
            mode: "async".into(),
            max_retries: 3,
            retry_delay_sec: 5,
            concurrency: 4,
        }
    }
}

/// Mailer configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MailerConfig {
    pub stub: bool,
    pub from: String,
    pub smtp: Option<SmtpConfig>,
}

/// SMTP configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub secure: bool,
    pub starttls: bool,
    pub user: Option<String>,
    pub password: Option<String>,
}

impl Default for SmtpConfig {
    fn default() -> Self {
        Self {
            host: "localhost".into(),
            port: 587,
            secure: false,
            starttls: true,
            user: None,
            password: None,
        }
    }
}

/// Storage configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StorageConfig {
    pub backend: String,
    pub path: Option<String>,
    pub bucket: Option<String>,
    pub region: Option<String>,
    pub endpoint: Option<String>,
}

/// Scheduler configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct SchedulerConfig {
    pub enable: bool,
    pub timezone: String,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            enable: true,
            timezone: "UTC".into(),
        }
    }
}

/// Middleware configuration
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct MiddlewareConfig {
    pub limit_payload: Option<LimitPayloadConfig>,
    pub cors: Option<CorsConfig>,
    pub compression: Option<CompressionConfig>,
    pub logger: Option<LoggerMiddlewareConfig>,
    pub catch_panic: Option<CatchPanicConfig>,
    pub timeout: Option<TimeoutConfig>,
    pub request_id: Option<RequestIdConfig>,
    pub concurrency_limiter: Option<ConcurrencyLimiterConfig>,
    pub secure_headers: Option<SecureHeadersConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct LimitPayloadConfig {
    pub enable: bool,
    pub max_size: String,
}

impl Default for LimitPayloadConfig {
    fn default() -> Self {
        Self {
            enable: true,
            max_size: "2mb".into(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct CorsConfig {
    pub enable: bool,
    pub allow_origins: Vec<String>,
    pub allow_methods: Vec<String>,
    pub allow_headers: Vec<String>,
    pub allow_credentials: bool,
    pub max_age_sec: u64,
}

impl Default for CorsConfig {
    fn default() -> Self {
        Self {
            enable: true,
            allow_origins: vec!["*".into()],
            allow_methods: vec!["GET".into(), "POST".into(), "PUT".into(), "DELETE".into(), "OPTIONS".into()],
            allow_headers: vec!["Content-Type".into(), "Authorization".into()],
            allow_credentials: false,
            max_age_sec: 86400,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct CompressionConfig {
    pub enable: bool,
}

impl Default for CompressionConfig {
    fn default() -> Self {
        Self { enable: true }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct LoggerMiddlewareConfig {
    pub enable: bool,
}

impl Default for LoggerMiddlewareConfig {
    fn default() -> Self {
        Self { enable: true }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct CatchPanicConfig {
    pub enable: bool,
}

impl Default for CatchPanicConfig {
    fn default() -> Self {
        Self { enable: true }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct TimeoutConfig {
    pub enable: bool,
    pub duration_sec: u64,
}

impl Default for TimeoutConfig {
    fn default() -> Self {
        Self {
            enable: true,
            duration_sec: 30,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct RequestIdConfig {
    pub enable: bool,
    pub header_name: String,
}

impl Default for RequestIdConfig {
    fn default() -> Self {
        Self {
            enable: true,
            header_name: "X-Request-Id".into(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ConcurrencyLimiterConfig {
    pub enable: bool,
    pub max_concurrent: usize,
}

impl Default for ConcurrencyLimiterConfig {
    fn default() -> Self {
        Self {
            enable: false,
            max_concurrent: 100,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct SecureHeadersConfig {
    pub enable: bool,
    pub x_frame_options: String,
    pub x_content_type_options: String,
    pub x_xss_protection: String,
    pub strict_transport_security: Option<String>,
    pub content_security_policy: Option<String>,
}

impl Default for SecureHeadersConfig {
    fn default() -> Self {
        Self {
            enable: true,
            x_frame_options: "DENY".into(),
            x_content_type_options: "nosniff".into(),
            x_xss_protection: "1; mode=block".into(),
            strict_transport_security: Some("max-age=31536000; includeSubDomains".into()),
            content_security_policy: None,
        }
    }
}
