//! # tenon-config
//!
//! Configuration management for the Tenon web framework.
//!
//! Features:
//! - Layered configuration (base.yaml < env.yaml < environment variables)
//! - Deep merging of configuration values
//! - Custom settings access with dot-notation paths
//! - Configuration validation

mod loader;
mod settings;
mod types;
mod validation;

#[cfg(test)]
mod tests;

pub use loader::load_config;
pub use settings::SettingsExt;
pub use types::*;
pub use validation::{ConfigValidator, ValidationError};

// Re-export for convenience
pub use tenon_core::error::{AppError, Result};
