//! S3 storage backend with improved error handling

use async_trait::async_trait;
use aws_sdk_s3::{
    config::Region,
    error::SdkError,
    operation::get_object::GetObjectError,
    operation::head_object::HeadObjectError,
    presigning::PresigningConfig,
    primitives::ByteStream,
    Client,
};
use std::time::Duration;
use tenon_core::error::{AppError, Result};
use tenon_core::traits::{PresignedUrlBackend, StorageBackend};

/// S3 storage backend
pub struct S3Storage {
    client: Client,
    bucket: String,
}

impl S3Storage {
    /// Create a new S3 storage
    pub async fn new(
        bucket: impl Into<String>,
        region: Option<String>,
        endpoint: Option<String>,
    ) -> Result<Self> {
        let mut config_loader = aws_config::from_env();

        if let Some(r) = region {
            config_loader = config_loader.region(Region::new(r));
        }

        let config = config_loader.load().await;

        let mut s3_config = aws_sdk_s3::config::Builder::from(&config);
        if let Some(ep) = endpoint {
            s3_config = s3_config.endpoint_url(ep).force_path_style(true);
        }

        let client = Client::from_conf(s3_config.build());
        let bucket_name = bucket.into();
        
        tracing::info!("S3 storage initialized for bucket: {}", bucket_name);
        
        Ok(Self {
            client,
            bucket: bucket_name,
        })
    }

    /// Get the bucket name
    pub fn bucket(&self) -> &str {
        &self.bucket
    }

    /// Check if the bucket exists and is accessible
    pub async fn health_check(&self) -> Result<bool> {
        self.client
            .head_bucket()
            .bucket(&self.bucket)
            .send()
            .await
            .map_err(|e| AppError::storage(format!("S3 health check failed: {}", e)))?;
        Ok(true)
    }

    /// Get object metadata
    pub async fn metadata(&self, path: &str) -> Result<Option<ObjectMetadata>> {
        match self.client
            .head_object()
            .bucket(&self.bucket)
            .key(path)
            .send()
            .await
        {
            Ok(output) => Ok(Some(ObjectMetadata {
                content_length: output.content_length().unwrap_or(0) as u64,
                content_type: output.content_type().map(String::from),
                last_modified: output.last_modified().map(|dt| dt.to_string()),
            })),
            Err(SdkError::ServiceError(err)) if is_not_found_error(err.err()) => Ok(None),
            Err(e) => Err(AppError::storage(format!("Failed to get metadata: {}", e))),
        }
    }
}

/// Object metadata
#[derive(Debug, Clone)]
pub struct ObjectMetadata {
    pub content_length: u64,
    pub content_type: Option<String>,
    pub last_modified: Option<String>,
}

/// Check if a HeadObject error is a "not found" error
fn is_not_found_error(err: &HeadObjectError) -> bool {
    matches!(err, HeadObjectError::NotFound(_))
}

/// Check if a GetObject error is a "not found" error
fn is_get_not_found_error(err: &GetObjectError) -> bool {
    matches!(err, GetObjectError::NoSuchKey(_))
}

#[async_trait]
impl StorageBackend for S3Storage {
    async fn put(&self, path: &str, data: Vec<u8>) -> Result<()> {
        self.client
            .put_object()
            .bucket(&self.bucket)
            .key(path)
            .body(ByteStream::from(data))
            .send()
            .await
            .map_err(|e| AppError::storage(format!("S3 PUT failed: {}", e)))?;

        tracing::debug!("Stored object: s3://{}/{}", self.bucket, path);
        Ok(())
    }

    async fn get(&self, path: &str) -> Result<Option<Vec<u8>>> {
        match self.client
            .get_object()
            .bucket(&self.bucket)
            .key(path)
            .send()
            .await
        {
            Ok(output) => {
                let data = output
                    .body
                    .collect()
                    .await
                    .map_err(|e| AppError::storage(format!("Failed to read S3 object: {}", e)))?;
                Ok(Some(data.into_bytes().to_vec()))
            }
            Err(SdkError::ServiceError(err)) if is_get_not_found_error(err.err()) => Ok(None),
            Err(e) => Err(AppError::storage(format!("S3 GET failed: {}", e))),
        }
    }

    async fn delete(&self, path: &str) -> Result<()> {
        self.client
            .delete_object()
            .bucket(&self.bucket)
            .key(path)
            .send()
            .await
            .map_err(|e| AppError::storage(format!("S3 DELETE failed: {}", e)))?;

        tracing::debug!("Deleted object: s3://{}/{}", self.bucket, path);
        Ok(())
    }

    async fn exists(&self, path: &str) -> Result<bool> {
        match self.client
            .head_object()
            .bucket(&self.bucket)
            .key(path)
            .send()
            .await
        {
            Ok(_) => Ok(true),
            Err(SdkError::ServiceError(err)) if is_not_found_error(err.err()) => Ok(false),
            Err(e) => Err(AppError::storage(format!("S3 HEAD failed: {}", e))),
        }
    }

    async fn list(&self, prefix: &str) -> Result<Vec<String>> {
        let mut files = Vec::new();
        let mut continuation_token: Option<String> = None;

        loop {
            let mut request = self.client
                .list_objects_v2()
                .bucket(&self.bucket)
                .prefix(prefix);

            if let Some(token) = continuation_token {
                request = request.continuation_token(token);
            }

            let output = request
                .send()
                .await
                .map_err(|e| AppError::storage(format!("S3 LIST failed: {}", e)))?;

            for obj in output.contents() {
                if let Some(key) = obj.key() {
                    files.push(key.to_string());
                }
            }

            if output.is_truncated() == Some(true) {
                continuation_token = output.next_continuation_token().map(String::from);
            } else {
                break;
            }
        }

        Ok(files)
    }
}

#[async_trait]
impl PresignedUrlBackend for S3Storage {
    async fn presigned_get(&self, path: &str, expires_in: Duration) -> Result<String> {
        let presign_config = PresigningConfig::expires_in(expires_in)
            .map_err(|e| AppError::storage(format!("Invalid presign config: {}", e)))?;

        let presigned = self.client
            .get_object()
            .bucket(&self.bucket)
            .key(path)
            .presigned(presign_config)
            .await
            .map_err(|e| AppError::storage(format!("Failed to generate presigned GET URL: {}", e)))?;

        Ok(presigned.uri().to_string())
    }

    async fn presigned_put(&self, path: &str, expires_in: Duration) -> Result<String> {
        let presign_config = PresigningConfig::expires_in(expires_in)
            .map_err(|e| AppError::storage(format!("Invalid presign config: {}", e)))?;

        let presigned = self.client
            .put_object()
            .bucket(&self.bucket)
            .key(path)
            .presigned(presign_config)
            .await
            .map_err(|e| AppError::storage(format!("Failed to generate presigned PUT URL: {}", e)))?;

        Ok(presigned.uri().to_string())
    }
}
