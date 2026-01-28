//! Cache backend trait

use crate::error::Result;
use async_trait::async_trait;
use std::time::Duration;

/// Cache backend trait for pluggable cache implementations
#[async_trait]
pub trait CacheBackend: Send + Sync {
    /// Get a value from the cache
    async fn get(&self, key: &str) -> Result<Option<Vec<u8>>>;

    /// Set a value in the cache with optional TTL
    async fn set(&self, key: &str, value: Vec<u8>, ttl: Option<Duration>) -> Result<()>;

    /// Delete a value from the cache
    async fn delete(&self, key: &str) -> Result<()>;

    /// Check if a key exists in the cache
    async fn exists(&self, key: &str) -> Result<bool>;

    /// Clear all values from the cache
    async fn clear(&self) -> Result<()>;
}

/// Extension trait for JSON operations (not object-safe)
/// This trait is automatically implemented for all types that implement CacheBackend.
#[allow(dead_code)]
#[async_trait]
pub trait CacheBackendExt: CacheBackend {
    /// Get a typed value from the cache (convenience method)
    async fn get_json<T: serde::de::DeserializeOwned + Send>(&self, key: &str) -> Result<Option<T>> {
        match self.get(key).await? {
            Some(bytes) => {
                let value = serde_json::from_slice(&bytes)?;
                Ok(Some(value))
            }
            None => Ok(None),
        }
    }

    /// Set a typed value in the cache (convenience method)
    async fn set_json<T: serde::Serialize + Send + Sync>(
        &self,
        key: &str,
        value: &T,
        ttl: Option<Duration>,
    ) -> Result<()> {
        let bytes = serde_json::to_vec(value)?;
        self.set(key, bytes, ttl).await
    }
}

// Blanket implementation
#[async_trait]
impl<C: CacheBackend + ?Sized> CacheBackendExt for C {}
