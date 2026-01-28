//! Database testing utilities

use tenon_config::DatabaseConfig;
use tenon_core::error::Result;
use tenon_db::{DatabaseConnection, DatabasePool};

/// Test database wrapper with transaction support
pub struct TestDb {
    db: DatabaseConnection,
}

impl TestDb {
    /// Create a new test database connection
    pub async fn new(config: &DatabaseConfig) -> Result<Self> {
        let db = DatabasePool::connect(config).await?;
        Ok(Self { db })
    }

    /// Create an in-memory SQLite database for testing
    pub async fn memory() -> Result<Self> {
        let db = DatabasePool::connect_url("sqlite::memory:").await?;
        Ok(Self { db })
    }

    /// Get the database connection
    pub fn connection(&self) -> &DatabaseConnection {
        &self.db
    }

    /// Run a test with automatic cleanup
    /// Note: This is a simple implementation. For proper transaction rollback,
    /// you would need to wrap the test in a transaction.
    pub async fn run_test<F, Fut, T>(&self, f: F) -> Result<T>
    where
        F: FnOnce(DatabaseConnection) -> Fut,
        Fut: std::future::Future<Output = Result<T>>,
    {
        // In a real implementation, we'd start a transaction here
        // and roll it back after the test
        f(self.db.clone()).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_memory_db() {
        let db = TestDb::memory().await;
        assert!(db.is_ok());
    }
}
