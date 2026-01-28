//! User trait and claims for authentication

use serde::{Deserialize, Serialize};

/// Claims that can be stored in a JWT token
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserClaims {
    /// User ID
    pub sub: String,
    /// User email (optional)
    pub email: Option<String>,
    /// User roles
    pub roles: Vec<String>,
    /// Additional custom claims
    #[serde(flatten)]
    pub extra: serde_json::Value,
}

impl UserClaims {
    /// Create new user claims
    pub fn new(user_id: impl Into<String>) -> Self {
        Self {
            sub: user_id.into(),
            email: None,
            roles: vec![],
            extra: serde_json::Value::Null,
        }
    }

    /// Set the email
    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(email.into());
        self
    }

    /// Add a role
    pub fn role(mut self, role: impl Into<String>) -> Self {
        self.roles.push(role.into());
        self
    }

    /// Set roles
    pub fn roles(mut self, roles: Vec<String>) -> Self {
        self.roles = roles;
        self
    }

    /// Add custom claim
    pub fn claim(mut self, key: impl Into<String>, value: impl Serialize) -> Self {
        if let Ok(v) = serde_json::to_value(value) {
            if self.extra.is_null() {
                self.extra = serde_json::json!({});
            }
            if let Some(obj) = self.extra.as_object_mut() {
                obj.insert(key.into(), v);
            }
        }
        self
    }

    /// Check if user has a specific role
    pub fn has_role(&self, role: &str) -> bool {
        self.roles.iter().any(|r| r == role)
    }

    /// Check if user has any of the specified roles
    pub fn has_any_role(&self, roles: &[&str]) -> bool {
        roles.iter().any(|r| self.has_role(r))
    }

    /// Check if user has all of the specified roles
    pub fn has_all_roles(&self, roles: &[&str]) -> bool {
        roles.iter().all(|r| self.has_role(r))
    }
}

/// Trait for models that can be authenticated
pub trait Authenticatable: Send + Sync {
    /// Get the unique identifier for authentication
    fn auth_id(&self) -> String;

    /// Get the email address
    fn email(&self) -> Option<&str> {
        None
    }

    /// Get the hashed password
    fn password_hash(&self) -> Option<&str> {
        None
    }

    /// Get the user's roles
    fn roles(&self) -> Vec<String> {
        vec![]
    }

    /// Convert to user claims
    fn to_claims(&self) -> UserClaims {
        let mut claims = UserClaims::new(self.auth_id());
        if let Some(email) = self.email() {
            claims = claims.email(email);
        }
        claims.roles(self.roles())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_claims() {
        let claims = UserClaims::new("user123")
            .email("test@example.com")
            .role("admin")
            .role("user")
            .claim("tenant_id", "tenant456");

        assert_eq!(claims.sub, "user123");
        assert_eq!(claims.email, Some("test@example.com".to_string()));
        assert!(claims.has_role("admin"));
        assert!(claims.has_role("user"));
        assert!(!claims.has_role("superadmin"));
    }

    #[test]
    fn test_role_checks() {
        let claims = UserClaims::new("user123")
            .role("admin")
            .role("editor");

        assert!(claims.has_any_role(&["admin", "superadmin"]));
        assert!(!claims.has_any_role(&["superadmin", "moderator"]));
        assert!(claims.has_all_roles(&["admin", "editor"]));
        assert!(!claims.has_all_roles(&["admin", "superadmin"]));
    }
}
