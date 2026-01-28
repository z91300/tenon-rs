//! # tenon-oauth2
//!
//! OAuth2 support for the Tenon web framework.
//!
//! Features:
//! - OAuth2 client for external providers (GitHub, Google, etc.)
//! - Provider abstraction for easy integration
//! - Token management

mod client;
mod providers;

pub use client::{OAuth2Client, OAuth2Config, OAuth2TokenResponse, OAuth2UserInfo};
pub use providers::{github::GitHubProvider, google::GoogleProvider, OAuthProvider};

// Re-export core types
pub use tenon_core::error::{AppError, Result};
