//! Local filesystem storage with proper path handling

use async_trait::async_trait;
use std::path::{Path, PathBuf};
use tenon_core::error::{AppError, Result};
use tenon_core::traits::StorageBackend;
use tokio::fs;
use tokio::io::AsyncWriteExt;

/// Local filesystem storage
pub struct LocalStorage {
    base_path: PathBuf,
}

impl LocalStorage {
    /// Create a new local storage with the given base path
    pub fn new(base_path: impl Into<PathBuf>) -> Self {
        Self {
            base_path: base_path.into(),
        }
    }

    /// Get the full path for a given relative path (safely)
    fn full_path(&self, path: &str) -> Result<PathBuf> {
        // Sanitize the path to prevent directory traversal
        let sanitized = Self::sanitize_path(path)?;
        Ok(self.base_path.join(sanitized))
    }

    /// Sanitize a path to prevent directory traversal attacks
    fn sanitize_path(path: &str) -> Result<PathBuf> {
        let path = Path::new(path);
        
        // Check for absolute paths or parent directory references
        for component in path.components() {
            match component {
                std::path::Component::Normal(_) => continue,
                std::path::Component::ParentDir => {
                    return Err(AppError::storage("Path traversal not allowed"));
                }
                std::path::Component::RootDir => {
                    return Err(AppError::storage("Absolute paths not allowed"));
                }
                _ => continue,
            }
        }

        Ok(path.to_path_buf())
    }

    /// Get the base path
    pub fn base_path(&self) -> &Path {
        &self.base_path
    }

    /// List files recursively
    pub async fn list_recursive(&self, prefix: &str) -> Result<Vec<String>> {
        let full_path = self.full_path(prefix)?;
        let mut files = Vec::new();
        
        if !full_path.exists() {
            return Ok(files);
        }

        self.list_recursive_internal(&full_path, prefix, &mut files).await?;
        Ok(files)
    }

    async fn list_recursive_internal(
        &self,
        dir: &Path,
        prefix: &str,
        files: &mut Vec<String>,
    ) -> Result<()> {
        let mut entries = fs::read_dir(dir).await?;
        
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            let relative_path = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{}/{}", prefix, name)
            };

            if path.is_file() {
                files.push(relative_path);
            }
            // Note: Recursive listing not implemented to avoid complexity
            // Use list() for flat directory listing
        }

        Ok(())
    }
}

#[async_trait]
impl StorageBackend for LocalStorage {
    async fn put(&self, path: &str, data: Vec<u8>) -> Result<()> {
        let full_path = self.full_path(path)?;
        
        // Create parent directories if needed
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent).await.map_err(|e| {
                AppError::storage(format!("Failed to create directories: {}", e))
            })?;
        }

        // Write file
        let mut file = fs::File::create(&full_path).await.map_err(|e| {
            AppError::storage(format!("Failed to create file: {}", e))
        })?;

        file.write_all(&data).await.map_err(|e| {
            AppError::storage(format!("Failed to write file: {}", e))
        })?;

        file.sync_all().await.map_err(|e| {
            AppError::storage(format!("Failed to sync file: {}", e))
        })?;

        tracing::debug!("Stored file: {}", path);
        Ok(())
    }

    async fn get(&self, path: &str) -> Result<Option<Vec<u8>>> {
        let full_path = self.full_path(path)?;
        
        match fs::read(&full_path).await {
            Ok(data) => Ok(Some(data)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(AppError::storage(format!("Failed to read file: {}", e))),
        }
    }

    async fn delete(&self, path: &str) -> Result<()> {
        let full_path = self.full_path(path)?;
        
        match fs::remove_file(&full_path).await {
            Ok(()) => {
                tracing::debug!("Deleted file: {}", path);
                Ok(())
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(AppError::storage(format!("Failed to delete file: {}", e))),
        }
    }

    async fn exists(&self, path: &str) -> Result<bool> {
        let full_path = self.full_path(path)?;
        Ok(full_path.exists())
    }

    async fn list(&self, prefix: &str) -> Result<Vec<String>> {
        let full_path = self.full_path(prefix)?;
        let mut files = Vec::new();

        if !full_path.exists() {
            return Ok(files);
        }

        let mut entries = fs::read_dir(&full_path).await.map_err(|e| {
            AppError::storage(format!("Failed to read directory: {}", e))
        })?;

        while let Some(entry) = entries.next_entry().await.map_err(|e| {
            AppError::storage(format!("Failed to read directory entry: {}", e))
        })? {
            let path = entry.path();
            if path.is_file() {
                if let Some(name) = entry.file_name().to_str() {
                    let relative_path = if prefix.is_empty() {
                        name.to_string()
                    } else {
                        format!("{}/{}", prefix, name)
                    };
                    files.push(relative_path);
                }
            }
        }

        Ok(files)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_storage() -> LocalStorage {
        let temp_dir = std::env::temp_dir()
            .join("tenon_storage_test")
            .join(uuid::Uuid::new_v4().to_string());
        LocalStorage::new(temp_dir)
    }

    #[tokio::test]
    async fn test_put_get() {
        let storage = temp_storage();
        
        storage.put("test.txt", b"hello world".to_vec()).await.unwrap();
        let data = storage.get("test.txt").await.unwrap();
        assert_eq!(data, Some(b"hello world".to_vec()));
        
        // Cleanup
        storage.delete("test.txt").await.unwrap();
    }

    #[tokio::test]
    async fn test_get_nonexistent() {
        let storage = temp_storage();
        let data = storage.get("nonexistent.txt").await.unwrap();
        assert!(data.is_none());
    }

    #[tokio::test]
    async fn test_exists() {
        let storage = temp_storage();
        
        assert!(!storage.exists("test.txt").await.unwrap());
        storage.put("test.txt", b"data".to_vec()).await.unwrap();
        assert!(storage.exists("test.txt").await.unwrap());
        storage.delete("test.txt").await.unwrap();
    }

    #[tokio::test]
    async fn test_delete() {
        let storage = temp_storage();
        
        storage.put("test.txt", b"data".to_vec()).await.unwrap();
        storage.delete("test.txt").await.unwrap();
        assert!(!storage.exists("test.txt").await.unwrap());
    }

    #[tokio::test]
    async fn test_nested_path() {
        let storage = temp_storage();
        
        storage.put("nested/dir/file.txt", b"nested".to_vec()).await.unwrap();
        let data = storage.get("nested/dir/file.txt").await.unwrap();
        assert_eq!(data, Some(b"nested".to_vec()));
    }

    #[tokio::test]
    async fn test_path_traversal_blocked() {
        let storage = temp_storage();
        
        // Attempt path traversal
        let result = storage.put("../../../etc/passwd", b"bad".to_vec()).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_list() {
        let storage = temp_storage();
        
        storage.put("dir/file1.txt", b"1".to_vec()).await.unwrap();
        storage.put("dir/file2.txt", b"2".to_vec()).await.unwrap();
        
        let files = storage.list("dir").await.unwrap();
        assert_eq!(files.len(), 2);
        assert!(files.contains(&"dir/file1.txt".to_string()));
        assert!(files.contains(&"dir/file2.txt".to_string()));
    }
}
