//! Authentication middleware

use crate::user::UserClaims;
use tenon_core::error::AppError;

#[cfg(feature = "jwt")]
use crate::jwt::{JwtAuth, TokenClaims};

/// Authentication middleware configuration
#[derive(Clone)]
pub struct AuthMiddleware {
    #[cfg(feature = "jwt")]
    jwt: Option<std::sync::Arc<JwtAuth>>,
}

impl AuthMiddleware {
    /// Create a new auth middleware
    pub fn new() -> Self {
        Self {
            #[cfg(feature = "jwt")]
            jwt: None,
        }
    }

    /// Configure JWT authentication
    #[cfg(feature = "jwt")]
    pub fn with_jwt(mut self, jwt: JwtAuth) -> Self {
        self.jwt = Some(std::sync::Arc::new(jwt));
        self
    }

    /// Verify a request and extract user claims
    #[cfg(feature = "jwt")]
    pub fn verify(&self, auth_header: Option<&str>) -> Result<TokenClaims, AppError> {
        let jwt = self.jwt.as_ref()
            .ok_or_else(|| AppError::auth("JWT not configured"))?;

        let header = auth_header
            .ok_or(AppError::Unauthorized)?;

        let token = JwtAuth::extract_bearer_token(header)
            .ok_or(AppError::Unauthorized)?;

        jwt.verify_access_token(token)
    }
}

impl Default for AuthMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

/// Trait for requiring authentication on handlers
pub trait RequireAuth {
    /// Get the required roles (empty means any authenticated user)
    fn required_roles(&self) -> &[&str] {
        &[]
    }

    /// Check if the user has the required roles
    fn authorize(&self, claims: &UserClaims) -> Result<(), AppError> {
        let required = self.required_roles();
        if required.is_empty() {
            return Ok(());
        }

        if claims.has_any_role(required) {
            Ok(())
        } else {
            Err(AppError::Forbidden)
        }
    }
}

/// Require any authenticated user
#[allow(dead_code)]
pub struct RequireAuthenticated;

impl RequireAuth for RequireAuthenticated {}

/// Require specific roles
#[allow(dead_code)]
pub struct RequireRoles<'a> {
    roles: &'a [&'a str],
}

#[allow(dead_code)]
impl<'a> RequireRoles<'a> {
    pub fn new(roles: &'a [&'a str]) -> Self {
        Self { roles }
    }
}

impl<'a> RequireAuth for RequireRoles<'a> {
    fn required_roles(&self) -> &[&str] {
        self.roles
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_require_authenticated() {
        let claims = UserClaims::new("user123");
        let auth = RequireAuthenticated;
        assert!(auth.authorize(&claims).is_ok());
    }

    #[test]
    fn test_require_roles_success() {
        let claims = UserClaims::new("user123").role("admin");
        let auth = RequireRoles::new(&["admin", "superadmin"]);
        assert!(auth.authorize(&claims).is_ok());
    }

    #[test]
    fn test_require_roles_failure() {
        let claims = UserClaims::new("user123").role("user");
        let auth = RequireRoles::new(&["admin", "superadmin"]);
        assert!(auth.authorize(&claims).is_err());
    }
}
