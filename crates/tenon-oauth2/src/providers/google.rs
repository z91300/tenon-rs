//! Google OAuth2 provider

use super::OAuthProvider;
use crate::OAuth2UserInfo;
use tenon_core::error::{AppError, Result};

/// Google OAuth2 provider
pub struct GoogleProvider;

impl OAuthProvider for GoogleProvider {
    fn name() -> &'static str {
        "google"
    }

    fn auth_url() -> &'static str {
        "https://accounts.google.com/o/oauth2/v2/auth"
    }

    fn token_url() -> &'static str {
        "https://oauth2.googleapis.com/token"
    }

    fn user_info_url() -> &'static str {
        "https://www.googleapis.com/oauth2/v2/userinfo"
    }

    fn default_scopes() -> &'static [&'static str] {
        &[
            "https://www.googleapis.com/auth/userinfo.email",
            "https://www.googleapis.com/auth/userinfo.profile",
        ]
    }

    fn parse_user_info(json: serde_json::Value) -> Result<OAuth2UserInfo> {
        let id = json["id"]
            .as_str()
            .map(String::from)
            .ok_or_else(|| AppError::auth("Missing id in Google response"))?;

        Ok(OAuth2UserInfo {
            id,
            email: json["email"].as_str().map(String::from),
            name: json["name"].as_str().map(String::from),
            avatar_url: json["picture"].as_str().map(String::from),
            provider: "google".to_string(),
            extra: json,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_parse_google_user_info() {
        let json = json!({
            "id": "123456789",
            "email": "test@gmail.com",
            "name": "Test User",
            "picture": "https://lh3.googleusercontent.com/photo.jpg"
        });

        let user_info = GoogleProvider::parse_user_info(json).unwrap();
        assert_eq!(user_info.id, "123456789");
        assert_eq!(user_info.email, Some("test@gmail.com".to_string()));
        assert_eq!(user_info.name, Some("Test User".to_string()));
        assert_eq!(user_info.provider, "google");
    }

    #[test]
    fn test_google_urls() {
        assert!(GoogleProvider::auth_url().contains("accounts.google.com"));
        assert!(GoogleProvider::token_url().contains("googleapis.com"));
        assert!(GoogleProvider::user_info_url().contains("googleapis.com"));
    }
}
