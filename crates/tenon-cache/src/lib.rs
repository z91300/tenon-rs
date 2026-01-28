//! # tenon-cache
//!
//! Cache support for the Tenon web framework.
//!
//! Features:
//! - In-memory cache using moka (with per-key TTL support)
//! - Redis cache backend
//! - Unified Cache trait

#[cfg(feature = "memory")]
mod memory;
#[cfg(feature = "redis")]
mod redis_cache;

#[cfg(feature = "memory")]
pub use memory::MemoryCache;
#[cfg(feature = "redis")]
pub use redis_cache::RedisCache;

// Re-export the CacheBackend trait
pub use tenon_core::traits::{CacheBackend, CacheBackendExt};
pub use tenon_core::error::{AppError, Result};

use std::sync::Arc;
use tenon_config::CacheConfig;

/// Create a cache instance from configuration
pub async fn create_cache(config: &CacheConfig) -> Result<Arc<dyn CacheBackend>> {
    match config.backend.as_str() {
        #[cfg(feature = "memory")]
        "memory" => {
            let cache = MemoryCache::new(10_000, config.ttl_sec);
            Ok(Arc::new(cache))
        }
        #[cfg(feature = "redis")]
        "redis" => {
            let url = config.url.as_deref().unwrap_or("redis://127.0.0.1/");
            let cache = RedisCache::new(url, config.ttl_sec).await?;
            Ok(Arc::new(cache))
        }
        backend => Err(AppError::cache(format!("Unknown cache backend: {}", backend))),
    }
}
