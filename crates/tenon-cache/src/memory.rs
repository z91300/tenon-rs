//! In-memory cache using moka with per-key TTL support

use async_trait::async_trait;
use moka::future::Cache as MokaCache;
use std::time::Duration;
use tenon_core::error::Result;
use tenon_core::traits::CacheBackend;

/// Cache entry with expiration tracking
#[derive(Clone)]
struct CacheEntry {
    data: Vec<u8>,
    expires_at: Option<std::time::Instant>,
}

impl CacheEntry {
    fn new(data: Vec<u8>, ttl: Option<Duration>) -> Self {
        let expires_at = ttl.map(|d| std::time::Instant::now() + d);
        Self { data, expires_at }
    }

    fn is_expired(&self) -> bool {
        self.expires_at
            .map(|exp| std::time::Instant::now() > exp)
            .unwrap_or(false)
    }
}

/// In-memory cache with per-key TTL support
pub struct MemoryCache {
    /// Primary cache with global TTL for automatic eviction
    cache: MokaCache<String, CacheEntry>,
    /// Default TTL for entries without explicit TTL
    default_ttl: Duration,
    /// Max capacity
    max_capacity: u64,
}

impl MemoryCache {
    /// Create a new memory cache
    pub fn new(max_capacity: u64, default_ttl_sec: u64) -> Self {
        // Use a longer TTL for moka's internal eviction since we handle TTL ourselves
        let cache = MokaCache::builder()
            .max_capacity(max_capacity)
            .time_to_live(Duration::from_secs(default_ttl_sec * 2))
            .build();

        Self {
            cache,
            default_ttl: Duration::from_secs(default_ttl_sec),
            max_capacity,
        }
    }

    /// Create with custom configuration
    pub fn with_config(max_capacity: u64, default_ttl: Duration) -> Self {
        let cache = MokaCache::builder()
            .max_capacity(max_capacity)
            .time_to_live(default_ttl * 2)
            .build();

        Self {
            cache,
            default_ttl,
            max_capacity,
        }
    }

    /// Get the number of entries in the cache
    pub fn len(&self) -> u64 {
        self.cache.entry_count()
    }

    /// Check if the cache is empty
    pub fn is_empty(&self) -> bool {
        self.cache.entry_count() == 0
    }

    /// Get the maximum capacity
    pub fn max_capacity(&self) -> u64 {
        self.max_capacity
    }
}

impl Default for MemoryCache {
    fn default() -> Self {
        Self::new(10_000, 3600)
    }
}

#[async_trait]
impl CacheBackend for MemoryCache {
    async fn get(&self, key: &str) -> Result<Option<Vec<u8>>> {
        match self.cache.get(key).await {
            Some(entry) => {
                // Check if entry has expired (per-key TTL)
                if entry.is_expired() {
                    self.cache.remove(key).await;
                    Ok(None)
                } else {
                    Ok(Some(entry.data))
                }
            }
            None => Ok(None),
        }
    }

    async fn set(&self, key: &str, value: Vec<u8>, ttl: Option<Duration>) -> Result<()> {
        let actual_ttl = ttl.or(Some(self.default_ttl));
        let entry = CacheEntry::new(value, actual_ttl);
        self.cache.insert(key.to_string(), entry).await;
        Ok(())
    }

    async fn delete(&self, key: &str) -> Result<()> {
        self.cache.remove(key).await;
        Ok(())
    }

    async fn exists(&self, key: &str) -> Result<bool> {
        match self.cache.get(key).await {
            Some(entry) => {
                if entry.is_expired() {
                    self.cache.remove(key).await;
                    Ok(false)
                } else {
                    Ok(true)
                }
            }
            None => Ok(false),
        }
    }

    async fn clear(&self) -> Result<()> {
        self.cache.invalidate_all();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CacheBackendExt;

    #[tokio::test]
    async fn test_cache_set_get() {
        let cache = MemoryCache::default();
        cache.set("key1", b"value1".to_vec(), None).await.unwrap();
        let val = cache.get("key1").await.unwrap();
        assert_eq!(val, Some(b"value1".to_vec()));
    }

    #[tokio::test]
    async fn test_cache_delete() {
        let cache = MemoryCache::default();
        cache.set("key1", b"value1".to_vec(), None).await.unwrap();
        cache.delete("key1").await.unwrap();
        let val = cache.get("key1").await.unwrap();
        assert!(val.is_none());
    }

    #[tokio::test]
    async fn test_cache_exists() {
        let cache = MemoryCache::default();
        assert!(!cache.exists("key1").await.unwrap());
        cache.set("key1", b"value1".to_vec(), None).await.unwrap();
        assert!(cache.exists("key1").await.unwrap());
    }

    #[tokio::test]
    async fn test_cache_clear() {
        let cache = MemoryCache::default();
        cache.set("key1", b"value1".to_vec(), None).await.unwrap();
        cache.set("key2", b"value2".to_vec(), None).await.unwrap();
        cache.clear().await.unwrap();
        assert!(!cache.exists("key1").await.unwrap());
        assert!(!cache.exists("key2").await.unwrap());
    }

    #[tokio::test]
    async fn test_cache_per_key_ttl_expiry() {
        let cache = MemoryCache::new(100, 3600);
        
        // Set with very short TTL
        cache.set("key1", b"value1".to_vec(), Some(Duration::from_millis(10))).await.unwrap();
        
        // Should exist immediately
        assert!(cache.exists("key1").await.unwrap());
        
        // Wait for expiry
        tokio::time::sleep(Duration::from_millis(50)).await;
        
        // Should be expired now
        assert!(!cache.exists("key1").await.unwrap());
        assert!(cache.get("key1").await.unwrap().is_none());
    }

    #[tokio::test]
    async fn test_cache_json_helper() {
        let cache = MemoryCache::default();
        
        #[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
        struct User {
            name: String,
            age: u32,
        }
        
        let user = User { name: "Alice".into(), age: 30 };
        cache.set_json("user:1", &user, None).await.unwrap();
        
        let retrieved: Option<User> = cache.get_json("user:1").await.unwrap();
        assert_eq!(retrieved, Some(user));
    }
}
