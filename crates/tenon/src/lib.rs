//! # Tenon
//!
//! A high-productivity Rust web framework based on [Salvo](https://salvo.rs),
//! inspired by Ruby on Rails.
//!
//! ## Features
//!
//! - **Convention over Configuration** - Sensible defaults, minimal boilerplate
//! - **Full-stack** - Controllers, Models, Workers, Mailers, Tasks, Scheduler
//! - **CLI-driven** - Code generation, migrations, task running
//! - **Feature-gated** - Only compile what you need
//! - **Fast** - Built on Salvo for high performance
//!
//! ## Quick Start
//!
//! ```ignore
//! use tenon::prelude::*;
//!
//! #[handler]
//! async fn hello() -> &'static str {
//!     "Hello, World!"
//! }
//!
//! #[tokio::main]
//! async fn main() {
//!     let router = Router::new().get(hello);
//!     let listener = TcpListener::new("127.0.0.1:3000").bind().await;
//!     Server::new(listener).serve(router).await;
//! }
//! ```
//!
//! ## Feature Flags
//!
//! | Feature | Description |
//! |---------|-------------|
//! | `db-postgres` | PostgreSQL support |
//! | `db-mysql` | MySQL support |
//! | `db-sqlite` | SQLite support |
//! | `cache-memory` | In-memory cache (moka) |
//! | `cache-redis` | Redis cache |
//! | `storage-local` | Local filesystem storage |
//! | `storage-s3` | S3 storage |
//! | `workers-memory` | In-memory job queue |
//! | `workers-redis` | Redis job queue |
//! | `auth` | JWT/Session authentication |
//! | `oauth2` | OAuth2 support |
//! | `mailer` | Email support |
//! | `scheduler` | Cron scheduler |
//! | `oapi` | OpenAPI docs |

// Re-export core crates
pub use tenon_core as core;
pub use tenon_config as config;
pub use tenon_db as db;
pub use tenon_cache as cache;
pub use tenon_storage as storage;
pub use tenon_workers as workers;
pub use tenon_testing as testing;

// Re-export optional crates
#[cfg(feature = "auth")]
pub use tenon_auth as auth;
#[cfg(feature = "oauth2")]
pub use tenon_oauth2 as oauth2;
#[cfg(any(feature = "mailer", feature = "mailer-stub"))]
pub use tenon_mailer as mailer;
#[cfg(feature = "scheduler")]
pub use tenon_scheduler as scheduler;

// Re-export commonly used types from core
pub use tenon_core::{
    AppContext, AppError, DefaultHooks, Hooks, Result, SharedStore,
    controller, crud_routes, routes,
};

// Re-export task types
pub use tenon_core::traits::{CliTask, TaskRegistry};

// Re-export config types
pub use tenon_config::{load_config, Config, SettingsExt};

// Re-export database types
pub use tenon_db::{DbAppContext, DatabasePool, Migrator};

// Re-export salvo
pub use salvo;
pub use async_trait::async_trait;

/// Prelude module for common imports
pub mod prelude {
    // Core types
    pub use crate::{AppContext, AppError, DefaultHooks, Hooks, Result};
    pub use crate::{controller, crud_routes, routes};
    
    // Config
    pub use crate::config::{load_config, Config, SettingsExt};
    
    // Database
    pub use crate::db::{DbAppContext, DatabasePool, Migrator};
    
    // Cache trait
    pub use tenon_core::traits::CacheBackend;
    
    // Storage trait
    pub use tenon_core::traits::StorageBackend;
    
    // Workers
    pub use crate::workers::{Worker, WorkerRegistry, Job};
    
    // Tasks
    pub use crate::{CliTask, TaskRegistry};
    
    // Auth (if enabled)
    #[cfg(feature = "auth")]
    pub use crate::auth::{JwtAuth, PasswordHasher, UserClaims};
    
    // Scheduler (if enabled)
    #[cfg(feature = "scheduler")]
    pub use crate::scheduler::{Scheduler, Task};
    
    // Re-export async_trait
    pub use async_trait::async_trait;
    
    // Re-export salvo prelude (includes #[handler] macro)
    pub use salvo::prelude::*;
    
    // OpenAPI endpoint macro (if enabled)
    #[cfg(feature = "oapi")]
    pub use salvo::oapi::endpoint;
}

/// Initialize the framework (sets up logging, loads .env)
pub fn init() {
    // Load .env file
    dotenvy::dotenv().ok();
    
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("tenon=info".parse().unwrap())
                .add_directive("salvo=info".parse().unwrap())
        )
        .init();
}

/// Initialize with custom log level
pub fn init_with_level(level: &str) {
    dotenvy::dotenv().ok();
    
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(format!("tenon={}", level).parse().unwrap())
                .add_directive(format!("salvo={}", level).parse().unwrap())
        )
        .init();
}
