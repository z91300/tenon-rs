//! Storage backend trait

use crate::error::Result;
use async_trait::async_trait;
use std::time::Duration;

/// Storage backend trait for pluggable storage implementations
#[async_trait]
pub trait StorageBackend: Send + Sync {
    /// Store a file
    async fn put(&self, path: &str, content: Vec<u8>) -> Result<()>;

    /// Retrieve a file
    async fn get(&self, path: &str) -> Result<Option<Vec<u8>>>;

    /// Delete a file
    async fn delete(&self, path: &str) -> Result<()>;

    /// Check if a file exists
    async fn exists(&self, path: &str) -> Result<bool>;

    /// List files in a directory
    async fn list(&self, prefix: &str) -> Result<Vec<String>>;
}

/// Trait for storage backends that support presigned URLs
#[async_trait]
pub trait PresignedUrlBackend: StorageBackend {
    /// Generate a presigned URL for downloading
    async fn presigned_get(&self, path: &str, expires_in: Duration) -> Result<String>;

    /// Generate a presigned URL for uploading
    async fn presigned_put(&self, path: &str, expires_in: Duration) -> Result<String>;
}
