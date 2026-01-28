//! GitHub OAuth2 provider

use super::OAuthProvider;
use crate::OAuth2UserInfo;
use tenon_core::error::{AppError, Result};

/// GitHub OAuth2 provider
pub struct GitHubProvider;

impl OAuthProvider for GitHubProvider {
    fn name() -> &'static str {
        "github"
    }

    fn auth_url() -> &'static str {
        "https://github.com/login/oauth/authorize"
    }

    fn token_url() -> &'static str {
        "https://github.com/login/oauth/access_token"
    }

    fn user_info_url() -> &'static str {
        "https://api.github.com/user"
    }

    fn default_scopes() -> &'static [&'static str] {
        &["read:user", "user:email"]
    }

    fn parse_user_info(json: serde_json::Value) -> Result<OAuth2UserInfo> {
        let id = json["id"]
            .as_i64()
            .map(|id| id.to_string())
            .or_else(|| json["id"].as_str().map(String::from))
            .ok_or_else(|| AppError::auth("Missing id in GitHub response"))?;

        Ok(OAuth2UserInfo {
            id,
            email: json["email"].as_str().map(String::from),
            name: json["name"]
                .as_str()
                .or(json["login"].as_str())
                .map(String::from),
            avatar_url: json["avatar_url"].as_str().map(String::from),
            provider: "github".to_string(),
            extra: json,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_parse_github_user_info() {
        let json = json!({
            "id": 12345,
            "login": "testuser",
            "name": "Test User",
            "email": "test@example.com",
            "avatar_url": "https://avatars.githubusercontent.com/u/12345"
        });

        let user_info = GitHubProvider::parse_user_info(json).unwrap();
        assert_eq!(user_info.id, "12345");
        assert_eq!(user_info.email, Some("test@example.com".to_string()));
        assert_eq!(user_info.name, Some("Test User".to_string()));
        assert_eq!(user_info.provider, "github");
    }

    #[test]
    fn test_github_urls() {
        assert!(GitHubProvider::auth_url().contains("github.com"));
        assert!(GitHubProvider::token_url().contains("github.com"));
        assert!(GitHubProvider::user_info_url().contains("api.github.com"));
    }
}
