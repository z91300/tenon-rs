//! JWT authentication

use crate::user::UserClaims;
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, TokenData, Validation};
use serde::{Deserialize, Serialize};
use tenon_config::JwtConfig;
use tenon_core::error::{AppError, Result};

/// JWT token claims
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenClaims {
    /// Subject (user ID)
    pub sub: String,
    /// Expiration time (Unix timestamp)
    pub exp: i64,
    /// Issued at time (Unix timestamp)
    pub iat: i64,
    /// Token type (access or refresh)
    pub typ: String,
    /// User email
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// User roles
    #[serde(default)]
    pub roles: Vec<String>,
    /// Issuer
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iss: Option<String>,
    /// Audience
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aud: Option<String>,
}

/// JWT token pair (access + refresh)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JwtTokenPair {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: i64,
}

/// JWT authentication service
pub struct JwtAuth {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    access_token_expiration: Duration,
    refresh_token_expiration: Duration,
    issuer: Option<String>,
    audience: Option<String>,
}

impl JwtAuth {
    /// Create a new JWT authentication service from config
    pub fn new(config: &JwtConfig) -> Result<Self> {
        if config.secret.is_empty() {
            return Err(AppError::auth("JWT secret cannot be empty"));
        }

        Ok(Self {
            encoding_key: EncodingKey::from_secret(config.secret.as_bytes()),
            decoding_key: DecodingKey::from_secret(config.secret.as_bytes()),
            access_token_expiration: Duration::seconds(config.access_token_expiration_sec as i64),
            refresh_token_expiration: Duration::seconds(config.refresh_token_expiration_sec as i64),
            issuer: config.issuer.clone(),
            audience: config.audience.clone(),
        })
    }

    /// Create from a secret string (for simple use cases)
    pub fn from_secret(secret: &str) -> Result<Self> {
        if secret.is_empty() {
            return Err(AppError::auth("JWT secret cannot be empty"));
        }

        Ok(Self {
            encoding_key: EncodingKey::from_secret(secret.as_bytes()),
            decoding_key: DecodingKey::from_secret(secret.as_bytes()),
            access_token_expiration: Duration::hours(1),
            refresh_token_expiration: Duration::days(7),
            issuer: None,
            audience: None,
        })
    }

    /// Generate a token pair for a user
    pub fn generate_tokens(&self, claims: &UserClaims) -> Result<JwtTokenPair> {
        let now = Utc::now();
        let access_exp = now + self.access_token_expiration;
        let refresh_exp = now + self.refresh_token_expiration;

        // Access token
        let access_claims = TokenClaims {
            sub: claims.sub.clone(),
            exp: access_exp.timestamp(),
            iat: now.timestamp(),
            typ: "access".to_string(),
            email: claims.email.clone(),
            roles: claims.roles.clone(),
            iss: self.issuer.clone(),
            aud: self.audience.clone(),
        };

        let access_token = encode(&Header::default(), &access_claims, &self.encoding_key)
            .map_err(|e| AppError::auth(format!("Failed to encode access token: {}", e)))?;

        // Refresh token
        let refresh_claims = TokenClaims {
            sub: claims.sub.clone(),
            exp: refresh_exp.timestamp(),
            iat: now.timestamp(),
            typ: "refresh".to_string(),
            email: None,
            roles: vec![],
            iss: self.issuer.clone(),
            aud: self.audience.clone(),
        };

        let refresh_token = encode(&Header::default(), &refresh_claims, &self.encoding_key)
            .map_err(|e| AppError::auth(format!("Failed to encode refresh token: {}", e)))?;

        Ok(JwtTokenPair {
            access_token,
            refresh_token,
            token_type: "Bearer".to_string(),
            expires_in: self.access_token_expiration.num_seconds(),
        })
    }

    /// Verify and decode an access token
    pub fn verify_access_token(&self, token: &str) -> Result<TokenClaims> {
        let claims = self.decode_token(token)?;
        
        if claims.typ != "access" {
            return Err(AppError::auth("Invalid token type"));
        }

        Ok(claims)
    }

    /// Verify and decode a refresh token
    pub fn verify_refresh_token(&self, token: &str) -> Result<TokenClaims> {
        let claims = self.decode_token(token)?;
        
        if claims.typ != "refresh" {
            return Err(AppError::auth("Invalid token type"));
        }

        Ok(claims)
    }

    /// Refresh tokens using a refresh token
    pub fn refresh_tokens(&self, refresh_token: &str) -> Result<JwtTokenPair> {
        let claims = self.verify_refresh_token(refresh_token)?;
        
        // Create new user claims from the refresh token
        let user_claims = UserClaims::new(&claims.sub);
        
        self.generate_tokens(&user_claims)
    }

    /// Decode a token without type checking
    fn decode_token(&self, token: &str) -> Result<TokenClaims> {
        let mut validation = Validation::default();
        
        if let Some(ref iss) = self.issuer {
            validation.set_issuer(&[iss]);
        }
        
        if let Some(ref aud) = self.audience {
            validation.set_audience(&[aud]);
        }

        let token_data: TokenData<TokenClaims> = decode(token, &self.decoding_key, &validation)
            .map_err(|e| AppError::auth(format!("Invalid token: {}", e)))?;

        Ok(token_data.claims)
    }

    /// Extract bearer token from Authorization header
    pub fn extract_bearer_token(auth_header: &str) -> Option<&str> {
        auth_header.strip_prefix("Bearer ").or_else(|| auth_header.strip_prefix("bearer "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_jwt_auth() -> JwtAuth {
        JwtAuth::from_secret("test_secret_key_that_is_long_enough").unwrap()
    }

    #[test]
    fn test_generate_and_verify_tokens() {
        let auth = test_jwt_auth();
        let claims = UserClaims::new("user123")
            .email("test@example.com")
            .role("admin");

        let tokens = auth.generate_tokens(&claims).unwrap();
        assert!(!tokens.access_token.is_empty());
        assert!(!tokens.refresh_token.is_empty());

        let verified = auth.verify_access_token(&tokens.access_token).unwrap();
        assert_eq!(verified.sub, "user123");
        assert_eq!(verified.email, Some("test@example.com".to_string()));
        assert!(verified.roles.contains(&"admin".to_string()));
    }

    #[test]
    fn test_refresh_tokens() {
        let auth = test_jwt_auth();
        let claims = UserClaims::new("user123");

        let tokens = auth.generate_tokens(&claims).unwrap();
        
        // Verify the refresh token is valid
        let verified_refresh = auth.verify_refresh_token(&tokens.refresh_token).unwrap();
        assert_eq!(verified_refresh.sub, "user123");
        
        // Generate new tokens using refresh
        let new_tokens = auth.refresh_tokens(&tokens.refresh_token).unwrap();
        assert!(!new_tokens.access_token.is_empty());
        assert!(!new_tokens.refresh_token.is_empty());
        
        // Verify the new access token is valid
        let verified_new = auth.verify_access_token(&new_tokens.access_token).unwrap();
        assert_eq!(verified_new.sub, "user123");
    }

    #[test]
    fn test_invalid_token() {
        let auth = test_jwt_auth();
        let result = auth.verify_access_token("invalid_token");
        assert!(result.is_err());
    }

    #[test]
    fn test_extract_bearer_token() {
        assert_eq!(
            JwtAuth::extract_bearer_token("Bearer abc123"),
            Some("abc123")
        );
        assert_eq!(
            JwtAuth::extract_bearer_token("bearer abc123"),
            Some("abc123")
        );
        assert_eq!(JwtAuth::extract_bearer_token("abc123"), None);
    }
}
