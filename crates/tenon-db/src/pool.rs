//! Database connection pool

use sea_orm::{ConnectOptions, Database, DatabaseConnection};
use std::time::Duration;
use tenon_config::DatabaseConfig;
use tenon_core::error::{AppError, Result};

/// Database connection pool manager
pub struct DatabasePool;

impl DatabasePool {
    /// Create a new database connection from configuration
    pub async fn connect(config: &DatabaseConfig) -> Result<DatabaseConnection> {
        let mut opt = ConnectOptions::new(&config.url);
        opt.max_connections(config.max_connections)
            .min_connections(config.min_connections)
            .connect_timeout(Duration::from_secs(config.connect_timeout_sec))
            .idle_timeout(Duration::from_secs(config.idle_timeout_sec))
            .sqlx_logging(config.enable_logging);

        let db = Database::connect(opt)
            .await
            .map_err(|e| AppError::database(format!("Failed to connect to database: {}", e)))?;

        tracing::info!("Database connection established");
        Ok(db)
    }

    /// Create a connection from a URL string
    pub async fn connect_url(url: &str) -> Result<DatabaseConnection> {
        let db = Database::connect(url)
            .await
            .map_err(|e| AppError::database(format!("Failed to connect to database: {}", e)))?;
        Ok(db)
    }

    /// Check if the database connection is healthy
    pub async fn health_check(db: &DatabaseConnection) -> Result<bool> {
        use sea_orm::{ConnectionTrait, Statement};
        
        let backend = db.get_database_backend();
        let query = match backend {
            sea_orm::DatabaseBackend::Postgres => "SELECT 1",
            sea_orm::DatabaseBackend::MySql => "SELECT 1",
            sea_orm::DatabaseBackend::Sqlite => "SELECT 1",
        };

        db.execute(Statement::from_string(backend, query.to_string()))
            .await
            .map_err(|e| AppError::database(format!("Health check failed: {}", e)))?;

        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenon_config::DatabaseConfig;

    #[tokio::test]
    async fn test_connect_sqlite_memory() {
        let config = DatabaseConfig {
            url: "sqlite::memory:".into(),
            ..Default::default()
        };
        let db = DatabasePool::connect(&config).await;
        assert!(db.is_ok());
    }

    #[tokio::test]
    async fn test_health_check() {
        let db = DatabasePool::connect_url("sqlite::memory:").await.unwrap();
        let healthy = DatabasePool::health_check(&db).await.unwrap();
        assert!(healthy);
    }
}
