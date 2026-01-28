//! # tenon-core
//!
//! Core abstractions for the Tenon web framework.
//!
//! This crate provides the foundational types and traits used throughout the Tenon ecosystem:
//! - `AppContext` - Application context for sharing resources
//! - `SharedStore` - Type-safe resource storage
//! - `Hooks` - Application lifecycle hooks
//! - `AppError` - Unified error handling
//! - Backend traits for cache, storage, queue, and mailer

pub mod app;
pub mod error;
pub mod routing;
pub mod traits;

// Re-exports
pub use app::{AppContext, DefaultHooks, Hooks, SharedStore};
pub use error::{AppError, Result};

// Re-export salvo for downstream crates
pub use salvo;
pub use async_trait::async_trait;

/// Prelude module for common imports
pub mod prelude {
    pub use crate::app::{AppContext, Hooks};
    pub use crate::error::{AppError, Result};
    pub use crate::traits::*;
    pub use crate::{controller, crud_routes, routes};
    pub use async_trait::async_trait;
    pub use salvo;
    pub use salvo::prelude::*;
}
