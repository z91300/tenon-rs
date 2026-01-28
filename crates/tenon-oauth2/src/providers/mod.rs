//! OAuth2 provider implementations

pub mod github;
pub mod google;

use crate::OAuth2UserInfo;
use tenon_core::error::Result;

/// Trait for OAuth2 providers
pub trait OAuthProvider {
    /// Provider name
    fn name() -> &'static str;

    /// Authorization URL
    fn auth_url() -> &'static str;

    /// Token URL
    fn token_url() -> &'static str;

    /// User info URL
    fn user_info_url() -> &'static str;

    /// Default scopes
    fn default_scopes() -> &'static [&'static str];

    /// Parse provider-specific user info into common format
    fn parse_user_info(json: serde_json::Value) -> Result<OAuth2UserInfo>;
}
