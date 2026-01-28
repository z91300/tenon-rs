//! # tenon-storage
//!
//! File storage support for the Tenon web framework.
//!
//! Features:
//! - Local filesystem storage
//! - S3 storage with presigned URLs
//! - Unified Storage trait

#[cfg(feature = "local")]
mod local;
#[cfg(feature = "s3")]
mod s3_storage;

#[cfg(feature = "local")]
pub use local::LocalStorage;
#[cfg(feature = "s3")]
pub use s3_storage::S3Storage;

// Re-export the StorageBackend trait
pub use tenon_core::traits::{PresignedUrlBackend, StorageBackend};
pub use tenon_core::error::{AppError, Result};

use std::sync::Arc;
use tenon_config::StorageConfig;

/// Create a storage instance from configuration
pub async fn create_storage(config: &StorageConfig) -> Result<Arc<dyn StorageBackend>> {
    match config.backend.as_str() {
        #[cfg(feature = "local")]
        "local" => {
            let path = config.path.as_deref().unwrap_or("./storage");
            let storage = LocalStorage::new(path);
            Ok(Arc::new(storage))
        }
        #[cfg(feature = "s3")]
        "s3" => {
            let bucket = config.bucket.as_ref()
                .ok_or_else(|| AppError::storage("S3 bucket is required"))?;
            let storage = S3Storage::new(
                bucket.clone(),
                config.region.clone(),
                config.endpoint.clone(),
            ).await?;
            Ok(Arc::new(storage))
        }
        backend => Err(AppError::storage(format!("Unknown storage backend: {}", backend))),
    }
}
