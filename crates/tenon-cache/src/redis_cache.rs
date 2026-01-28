//! Redis cache backend with connection pooling

use async_trait::async_trait;
use redis::aio::MultiplexedConnection;
use redis::AsyncCommands;
use std::time::Duration;
use tenon_core::error::{AppError, Result};
use tenon_core::traits::CacheBackend;
use tokio::sync::RwLock;

/// Redis cache with connection pooling
pub struct RedisCache {
    /// Redis client
    client: redis::Client,
    /// Cached connection (multiplexed for concurrent use)
    connection: RwLock<Option<MultiplexedConnection>>,
    /// Default TTL in seconds
    default_ttl: u64,
    /// Connection URL for reconnection
    #[allow(dead_code)]
    url: String,
}

impl RedisCache {
    /// Create a new Redis cache
    pub async fn new(url: &str, default_ttl_sec: u64) -> Result<Self> {
        let client = redis::Client::open(url)
            .map_err(|e| AppError::cache(format!("Failed to create Redis client: {}", e)))?;

        let cache = Self {
            client,
            connection: RwLock::new(None),
            default_ttl: default_ttl_sec,
            url: url.to_string(),
        };

        // Test connection
        cache.get_connection().await?;
        tracing::info!("Redis cache connected to {}", url);

        Ok(cache)
    }

    /// Get or create a connection
    async fn get_connection(&self) -> Result<MultiplexedConnection> {
        // Check if we have a valid connection
        {
            let guard = self.connection.read().await;
            if let Some(conn) = guard.as_ref() {
                return Ok(conn.clone());
            }
        }

        // Create new connection
        let mut guard = self.connection.write().await;
        
        // Double-check after acquiring write lock
        if let Some(conn) = guard.as_ref() {
            return Ok(conn.clone());
        }

        let conn = self.client
            .get_multiplexed_async_connection()
            .await
            .map_err(|e| AppError::cache(format!("Redis connection failed: {}", e)))?;

        *guard = Some(conn.clone());
        Ok(conn)
    }

    /// Check if the cache is healthy
    pub async fn health_check(&self) -> Result<bool> {
        let mut conn = self.get_connection().await?;
        let pong: String = redis::cmd("PING")
            .query_async(&mut conn)
            .await
            .map_err(|e| AppError::cache(format!("Redis health check failed: {}", e)))?;
        Ok(pong == "PONG")
    }

    /// Get cache statistics
    pub async fn stats(&self) -> Result<CacheStats> {
        let mut conn = self.get_connection().await?;
        let info: String = redis::cmd("INFO")
            .arg("stats")
            .query_async(&mut conn)
            .await
            .map_err(|e| AppError::cache(format!("Failed to get Redis stats: {}", e)))?;

        // Parse basic stats
        let mut hits = 0u64;
        let mut misses = 0u64;
        
        for line in info.lines() {
            if let Some(value) = line.strip_prefix("keyspace_hits:") {
                hits = value.trim().parse().unwrap_or(0);
            } else if let Some(value) = line.strip_prefix("keyspace_misses:") {
                misses = value.trim().parse().unwrap_or(0);
            }
        }

        Ok(CacheStats { hits, misses })
    }
}

/// Cache statistics
#[derive(Debug, Clone)]
pub struct CacheStats {
    pub hits: u64,
    pub misses: u64,
}

impl CacheStats {
    /// Calculate hit rate
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 {
            0.0
        } else {
            self.hits as f64 / total as f64
        }
    }
}

#[async_trait]
impl CacheBackend for RedisCache {
    async fn get(&self, key: &str) -> Result<Option<Vec<u8>>> {
        let mut conn = self.get_connection().await?;
        let data: Option<Vec<u8>> = conn
            .get(key)
            .await
            .map_err(|e| AppError::cache(format!("Redis GET failed: {}", e)))?;
        Ok(data)
    }

    async fn set(&self, key: &str, value: Vec<u8>, ttl: Option<Duration>) -> Result<()> {
        let mut conn = self.get_connection().await?;
        let ttl_secs = ttl.map(|d| d.as_secs()).unwrap_or(self.default_ttl);
        
        conn.set_ex::<_, _, ()>(key, value, ttl_secs)
            .await
            .map_err(|e| AppError::cache(format!("Redis SET failed: {}", e)))?;
        Ok(())
    }

    async fn delete(&self, key: &str) -> Result<()> {
        let mut conn = self.get_connection().await?;
        conn.del::<_, ()>(key)
            .await
            .map_err(|e| AppError::cache(format!("Redis DEL failed: {}", e)))?;
        Ok(())
    }

    async fn exists(&self, key: &str) -> Result<bool> {
        let mut conn = self.get_connection().await?;
        let exists: bool = conn
            .exists(key)
            .await
            .map_err(|e| AppError::cache(format!("Redis EXISTS failed: {}", e)))?;
        Ok(exists)
    }

    async fn clear(&self) -> Result<()> {
        let mut conn = self.get_connection().await?;
        redis::cmd("FLUSHDB")
            .query_async::<()>(&mut conn)
            .await
            .map_err(|e| AppError::cache(format!("Redis FLUSHDB failed: {}", e)))?;
        Ok(())
    }
}
