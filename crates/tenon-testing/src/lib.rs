//! # tenon-testing
//!
//! Testing utilities for the Tenon web framework.
//!
//! Features:
//! - TestServer for HTTP testing
//! - TestDb for database testing with transactions
//! - Assertion macros

mod assertions;
mod server;
mod db;

// Macros are exported via #[macro_export] directly to crate root
#[allow(unused_imports)]
pub use assertions::*;
pub use server::{TestResponse, TestServer};
pub use db::TestDb;

// Re-export core types
pub use tenon_core::error::{AppError, Result};
