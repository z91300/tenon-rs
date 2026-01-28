//! OAuth2 client implementation

use crate::providers::OAuthProvider;
use oauth2::{
    basic::BasicClient, reqwest::async_http_client, AuthUrl, AuthorizationCode, ClientId,
    ClientSecret, CsrfToken, PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, Scope,
    TokenResponse, TokenUrl,
};
use serde::{Deserialize, Serialize};
use tenon_core::error::{AppError, Result};

/// OAuth2 configuration
#[derive(Debug, Clone)]
pub struct OAuth2Config {
    pub client_id: String,
    pub client_secret: String,
    pub auth_url: String,
    pub token_url: String,
    pub redirect_url: String,
    pub scopes: Vec<String>,
}

/// OAuth2 token response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuth2TokenResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: Option<u64>,
    pub refresh_token: Option<String>,
    pub scope: Option<String>,
}

/// User info from OAuth2 provider
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuth2UserInfo {
    pub id: String,
    pub email: Option<String>,
    pub name: Option<String>,
    pub avatar_url: Option<String>,
    pub provider: String,
    #[serde(flatten)]
    pub extra: serde_json::Value,
}

/// OAuth2 client for handling authentication flows
pub struct OAuth2Client {
    client: BasicClient,
    scopes: Vec<Scope>,
    http_client: reqwest::Client,
}

impl OAuth2Client {
    /// Create a new OAuth2 client from configuration
    pub fn new(config: OAuth2Config) -> Result<Self> {
        let auth_url = AuthUrl::new(config.auth_url)
            .map_err(|e| AppError::auth(format!("Invalid auth URL: {}", e)))?;
        let token_url = TokenUrl::new(config.token_url)
            .map_err(|e| AppError::auth(format!("Invalid token URL: {}", e)))?;
        let redirect_url = RedirectUrl::new(config.redirect_url)
            .map_err(|e| AppError::auth(format!("Invalid redirect URL: {}", e)))?;

        let client = BasicClient::new(
            ClientId::new(config.client_id),
            Some(ClientSecret::new(config.client_secret)),
            auth_url,
            Some(token_url),
        )
        .set_redirect_uri(redirect_url);

        let scopes = config.scopes.into_iter().map(Scope::new).collect();

        Ok(Self {
            client,
            scopes,
            http_client: reqwest::Client::new(),
        })
    }

    /// Create from a provider configuration
    pub fn from_provider<P: OAuthProvider>(
        client_id: String,
        client_secret: String,
        redirect_url: String,
    ) -> Result<Self> {
        Self::new(OAuth2Config {
            client_id,
            client_secret,
            auth_url: P::auth_url().to_string(),
            token_url: P::token_url().to_string(),
            redirect_url,
            scopes: P::default_scopes().iter().map(|s| s.to_string()).collect(),
        })
    }

    /// Generate authorization URL with PKCE
    pub fn authorize_url(&self) -> (String, CsrfToken, PkceCodeVerifier) {
        let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();

        let mut auth_request = self.client.authorize_url(CsrfToken::new_random);

        for scope in &self.scopes {
            auth_request = auth_request.add_scope(scope.clone());
        }

        let (url, csrf_token) = auth_request.set_pkce_challenge(pkce_challenge).url();

        (url.to_string(), csrf_token, pkce_verifier)
    }

    /// Generate authorization URL without PKCE (for providers that don't support it)
    pub fn authorize_url_simple(&self) -> (String, CsrfToken) {
        let mut auth_request = self.client.authorize_url(CsrfToken::new_random);

        for scope in &self.scopes {
            auth_request = auth_request.add_scope(scope.clone());
        }

        let (url, csrf_token) = auth_request.url();

        (url.to_string(), csrf_token)
    }

    /// Exchange authorization code for tokens (with PKCE)
    pub async fn exchange_code(
        &self,
        code: &str,
        pkce_verifier: PkceCodeVerifier,
    ) -> Result<OAuth2TokenResponse> {
        let token_result = self
            .client
            .exchange_code(AuthorizationCode::new(code.to_string()))
            .set_pkce_verifier(pkce_verifier)
            .request_async(async_http_client)
            .await
            .map_err(|e| AppError::auth(format!("Token exchange failed: {:?}", e)))?;

        Ok(OAuth2TokenResponse {
            access_token: token_result.access_token().secret().clone(),
            token_type: "Bearer".to_string(),
            expires_in: token_result.expires_in().map(|d| d.as_secs()),
            refresh_token: token_result.refresh_token().map(|t| t.secret().clone()),
            scope: token_result
                .scopes()
                .map(|s| s.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(" ")),
        })
    }

    /// Exchange authorization code for tokens (without PKCE)
    pub async fn exchange_code_simple(&self, code: &str) -> Result<OAuth2TokenResponse> {
        let token_result = self
            .client
            .exchange_code(AuthorizationCode::new(code.to_string()))
            .request_async(async_http_client)
            .await
            .map_err(|e| AppError::auth(format!("Token exchange failed: {:?}", e)))?;

        Ok(OAuth2TokenResponse {
            access_token: token_result.access_token().secret().clone(),
            token_type: "Bearer".to_string(),
            expires_in: token_result.expires_in().map(|d| d.as_secs()),
            refresh_token: token_result.refresh_token().map(|t| t.secret().clone()),
            scope: token_result
                .scopes()
                .map(|s| s.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(" ")),
        })
    }

    /// Fetch user info from a provider
    pub async fn fetch_user_info<P: OAuthProvider>(
        &self,
        access_token: &str,
    ) -> Result<OAuth2UserInfo> {
        let response = self
            .http_client
            .get(P::user_info_url())
            .bearer_auth(access_token)
            .header("Accept", "application/json")
            .header("User-Agent", "Tenon-Framework")
            .send()
            .await
            .map_err(|e| AppError::auth(format!("Failed to fetch user info: {}", e)))?;

        if !response.status().is_success() {
            return Err(AppError::auth(format!(
                "User info request failed with status: {}",
                response.status()
            )));
        }

        let json: serde_json::Value = response
            .json()
            .await
            .map_err(|e| AppError::auth(format!("Failed to parse user info: {}", e)))?;

        P::parse_user_info(json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_oauth2_config() {
        let config = OAuth2Config {
            client_id: "test_id".to_string(),
            client_secret: "test_secret".to_string(),
            auth_url: "https://example.com/auth".to_string(),
            token_url: "https://example.com/token".to_string(),
            redirect_url: "https://myapp.com/callback".to_string(),
            scopes: vec!["read".to_string(), "write".to_string()],
        };

        let client = OAuth2Client::new(config);
        assert!(client.is_ok());
    }

    #[test]
    fn test_authorize_url() {
        let config = OAuth2Config {
            client_id: "test_id".to_string(),
            client_secret: "test_secret".to_string(),
            auth_url: "https://example.com/auth".to_string(),
            token_url: "https://example.com/token".to_string(),
            redirect_url: "https://myapp.com/callback".to_string(),
            scopes: vec!["read".to_string()],
        };

        let client = OAuth2Client::new(config).unwrap();
        let (url, csrf, _pkce) = client.authorize_url();

        assert!(url.contains("example.com/auth"));
        assert!(url.contains("client_id=test_id"));
        assert!(!csrf.secret().is_empty());
    }
}
