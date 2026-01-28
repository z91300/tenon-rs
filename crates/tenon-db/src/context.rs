//! Application context with database support

use sea_orm::DatabaseConnection;
use std::sync::Arc;
use tenon_config::Config;
use tenon_core::app::SharedStore;
use tenon_core::error::{AppError, Result};

use crate::DatabasePool;

/// Application context with database support
#[derive(Clone)]
pub struct DbAppContext {
    /// Configuration
    pub config: Arc<Config>,
    /// Database connection (optional)
    pub db: Option<Arc<DatabaseConnection>>,
    /// Shared store for custom resources
    pub store: Arc<SharedStore>,
}

impl DbAppContext {
    /// Create a new application context with database
    pub async fn new(config: Config) -> Result<Self> {
        let db = DatabasePool::connect(&config.database).await?;
        Ok(Self {
            config: Arc::new(config),
            db: Some(Arc::new(db)),
            store: Arc::new(SharedStore::new()),
        })
    }

    /// Create context without database (for testing or non-db use cases)
    pub fn new_without_db(config: Config) -> Self {
        Self {
            config: Arc::new(config),
            db: None,
            store: Arc::new(SharedStore::new()),
        }
    }

    /// Get the database connection
    /// 
    /// # Panics
    /// Panics if database is not initialized. Use `try_db()` for fallible access.
    pub fn db(&self) -> &DatabaseConnection {
        self.db.as_ref().expect("Database not initialized")
    }

    /// Try to get the database connection
    pub fn try_db(&self) -> Result<&DatabaseConnection> {
        self.db
            .as_ref()
            .map(|arc| arc.as_ref())
            .ok_or_else(|| AppError::database("Database not initialized"))
    }

    /// Check if database is available
    pub fn has_db(&self) -> bool {
        self.db.is_some()
    }

    /// Get the configuration
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Insert a resource into the shared store
    pub fn insert<T: Send + Sync + 'static>(&self, resource: T) -> Result<()> {
        self.store.insert(resource)
    }

    /// Get a resource from the shared store
    pub fn get<T: Send + Sync + 'static>(&self) -> Result<Option<Arc<T>>> {
        self.store.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenon_config::Config;

    #[test]
    fn test_app_context_without_db() {
        let config = Config::default();
        let ctx = DbAppContext::new_without_db(config);
        assert!(!ctx.has_db());
        assert_eq!(ctx.config().server.port, 3000);
    }

    #[test]
    fn test_app_context_insert_get_resource() {
        let config = Config::default();
        let ctx = DbAppContext::new_without_db(config);

        ctx.insert("test_string".to_string()).unwrap();
        let retrieved = ctx.get::<String>().unwrap();
        assert!(retrieved.is_some());
        assert_eq!(*retrieved.unwrap(), "test_string");
    }

    #[test]
    fn test_app_context_try_db_returns_error() {
        let config = Config::default();
        let ctx = DbAppContext::new_without_db(config);
        assert!(ctx.try_db().is_err());
    }

    #[test]
    #[should_panic(expected = "Database not initialized")]
    fn test_app_context_db_panic_when_none() {
        let config = Config::default();
        let ctx = DbAppContext::new_without_db(config);
        let _ = ctx.db();
    }
}
