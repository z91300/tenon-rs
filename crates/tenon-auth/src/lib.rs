//! # tenon-auth
//!
//! Authentication support for the Tenon web framework.
//!
//! Features:
//! - JWT authentication with access and refresh tokens
//! - Password hashing with Argon2
//! - User trait for authentication
//! - Middleware for route protection

#[cfg(feature = "jwt")]
pub mod jwt;
#[cfg(feature = "password")]
pub mod password;

mod middleware;
mod user;

pub use middleware::{AuthMiddleware, RequireAuth};
pub use user::{Authenticatable, UserClaims};

#[cfg(feature = "jwt")]
pub use jwt::{JwtAuth, JwtTokenPair, TokenClaims};
#[cfg(feature = "password")]
pub use password::{hash_password, verify_password, PasswordHasher};

// Re-export core types
pub use tenon_core::error::{AppError, Result};
