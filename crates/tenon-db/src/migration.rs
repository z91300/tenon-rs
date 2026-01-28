//! Database migration support with SQL injection protection

use sea_orm::{ConnectionTrait, DatabaseBackend, DatabaseConnection, Statement, Value};
use std::path::Path;
use tenon_core::error::{AppError, Result};

/// Migration record
#[derive(Debug, Clone)]
pub struct Migration {
    pub version: String,
    pub name: String,
    pub sql_up: String,
    pub sql_down: String,
}

/// Migration manager
pub struct Migrator {
    migrations: Vec<Migration>,
}

impl Migrator {
    /// Create a new empty migrator
    pub fn new() -> Self {
        Self { migrations: vec![] }
    }

    /// Load migrations from directory
    pub fn load_from_dir(dir: &Path) -> Result<Self> {
        let mut migrations = vec![];

        if !dir.exists() {
            tracing::warn!("Migrations directory does not exist: {:?}", dir);
            return Ok(Self { migrations });
        }

        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .map_err(|e| AppError::Io(e))?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|ext| ext == "sql"))
            .collect();

        entries.sort_by_key(|e| e.file_name());

        for entry in entries {
            let filename = entry.file_name().to_string_lossy().to_string();
            if let Some((version, name)) = parse_migration_filename(&filename) {
                let content = std::fs::read_to_string(entry.path())?;
                let (up, down) = parse_migration_content(&content);
                migrations.push(Migration {
                    version,
                    name,
                    sql_up: up,
                    sql_down: down,
                });
            }
        }

        tracing::info!("Loaded {} migrations from {:?}", migrations.len(), dir);
        Ok(Self { migrations })
    }

    /// Ensure migrations table exists
    async fn ensure_table(&self, db: &DatabaseConnection) -> Result<()> {
        let backend = db.get_database_backend();
        let sql = match backend {
            DatabaseBackend::Postgres => {
                r#"
                CREATE TABLE IF NOT EXISTS _migrations (
                    version VARCHAR(255) PRIMARY KEY,
                    name VARCHAR(255) NOT NULL,
                    applied_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
                )
                "#
            }
            DatabaseBackend::MySql => {
                r#"
                CREATE TABLE IF NOT EXISTS _migrations (
                    version VARCHAR(255) PRIMARY KEY,
                    name VARCHAR(255) NOT NULL,
                    applied_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
                )
                "#
            }
            DatabaseBackend::Sqlite => {
                r#"
                CREATE TABLE IF NOT EXISTS _migrations (
                    version TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    applied_at TEXT DEFAULT CURRENT_TIMESTAMP
                )
                "#
            }
        };

        db.execute(Statement::from_string(backend, sql.to_string()))
            .await
            .map_err(|e| AppError::database(format!("Failed to create migrations table: {}", e)))?;

        Ok(())
    }

    /// Get applied migrations (using parameterized query)
    async fn get_applied(&self, db: &DatabaseConnection) -> Result<Vec<String>> {
        let backend = db.get_database_backend();
        let rows = db
            .query_all(Statement::from_string(
                backend,
                "SELECT version FROM _migrations ORDER BY version".to_string(),
            ))
            .await
            .map_err(|e| AppError::database(format!("Failed to get applied migrations: {}", e)))?;

        let mut versions = vec![];
        for row in rows {
            if let Ok(v) = row.try_get::<String>("", "version") {
                versions.push(v);
            }
        }
        Ok(versions)
    }

    /// Insert migration record using parameterized query (SQL injection safe)
    async fn insert_migration_record(
        &self,
        db: &DatabaseConnection,
        version: &str,
        name: &str,
    ) -> Result<()> {
        let backend = db.get_database_backend();
        
        let stmt = match backend {
            DatabaseBackend::Postgres => {
                Statement::from_sql_and_values(
                    backend,
                    "INSERT INTO _migrations (version, name) VALUES ($1, $2)",
                    [Value::from(version), Value::from(name)],
                )
            }
            DatabaseBackend::MySql => {
                Statement::from_sql_and_values(
                    backend,
                    "INSERT INTO _migrations (version, name) VALUES (?, ?)",
                    [Value::from(version), Value::from(name)],
                )
            }
            DatabaseBackend::Sqlite => {
                Statement::from_sql_and_values(
                    backend,
                    "INSERT INTO _migrations (version, name) VALUES (?1, ?2)",
                    [Value::from(version), Value::from(name)],
                )
            }
        };

        db.execute(stmt)
            .await
            .map_err(|e| AppError::database(format!("Failed to record migration: {}", e)))?;

        Ok(())
    }

    /// Delete migration record using parameterized query (SQL injection safe)
    async fn delete_migration_record(&self, db: &DatabaseConnection, version: &str) -> Result<()> {
        let backend = db.get_database_backend();
        
        let stmt = match backend {
            DatabaseBackend::Postgres => {
                Statement::from_sql_and_values(
                    backend,
                    "DELETE FROM _migrations WHERE version = $1",
                    [Value::from(version)],
                )
            }
            DatabaseBackend::MySql => {
                Statement::from_sql_and_values(
                    backend,
                    "DELETE FROM _migrations WHERE version = ?",
                    [Value::from(version)],
                )
            }
            DatabaseBackend::Sqlite => {
                Statement::from_sql_and_values(
                    backend,
                    "DELETE FROM _migrations WHERE version = ?1",
                    [Value::from(version)],
                )
            }
        };

        db.execute(stmt)
            .await
            .map_err(|e| AppError::database(format!("Failed to delete migration record: {}", e)))?;

        Ok(())
    }

    /// Run pending migrations
    pub async fn migrate(&self, db: &DatabaseConnection) -> Result<Vec<String>> {
        self.ensure_table(db).await?;
        let applied = self.get_applied(db).await?;
        let mut ran = vec![];

        for m in &self.migrations {
            if !applied.contains(&m.version) {
                tracing::info!("Running migration: {} - {}", m.version, m.name);

                // Execute the migration SQL
                db.execute(Statement::from_string(
                    db.get_database_backend(),
                    m.sql_up.clone(),
                ))
                .await
                .map_err(|e| {
                    AppError::database(format!(
                        "Migration {} failed: {}",
                        m.version, e
                    ))
                })?;

                // Record the migration using parameterized query
                self.insert_migration_record(db, &m.version, &m.name)
                    .await?;

                ran.push(m.version.clone());
            }
        }

        if ran.is_empty() {
            tracing::info!("No pending migrations");
        } else {
            tracing::info!("Ran {} migrations", ran.len());
        }

        Ok(ran)
    }

    /// Rollback last migration
    pub async fn rollback(&self, db: &DatabaseConnection) -> Result<Option<String>> {
        self.ensure_table(db).await?;
        let applied = self.get_applied(db).await?;

        if let Some(last) = applied.last() {
            if let Some(m) = self.migrations.iter().find(|m| &m.version == last) {
                tracing::info!("Rolling back: {} - {}", m.version, m.name);

                // Execute the down migration
                if !m.sql_down.is_empty() {
                    db.execute(Statement::from_string(
                        db.get_database_backend(),
                        m.sql_down.clone(),
                    ))
                    .await
                    .map_err(|e| {
                        AppError::database(format!(
                            "Rollback {} failed: {}",
                            m.version, e
                        ))
                    })?;
                }

                // Delete the migration record using parameterized query
                self.delete_migration_record(db, &m.version).await?;

                return Ok(Some(m.version.clone()));
            }
        }

        tracing::info!("No migrations to rollback");
        Ok(None)
    }

    /// Get migration status
    pub async fn status(&self, db: &DatabaseConnection) -> Result<Vec<(String, String, bool)>> {
        self.ensure_table(db).await?;
        let applied = self.get_applied(db).await?;

        Ok(self
            .migrations
            .iter()
            .map(|m| {
                (
                    m.version.clone(),
                    m.name.clone(),
                    applied.contains(&m.version),
                )
            })
            .collect())
    }

    /// Get list of migrations
    pub fn list(&self) -> &[Migration] {
        &self.migrations
    }
}

impl Default for Migrator {
    fn default() -> Self {
        Self::new()
    }
}

/// Parse migration filename (format: VERSION_NAME.sql)
fn parse_migration_filename(filename: &str) -> Option<(String, String)> {
    let name = filename.trim_end_matches(".sql");
    let parts: Vec<&str> = name.splitn(2, '_').collect();
    if parts.len() == 2 {
        Some((parts[0].to_string(), parts[1].to_string()))
    } else {
        None
    }
}

/// Parse migration content into up and down sections
fn parse_migration_content(content: &str) -> (String, String) {
    let mut up = String::new();
    let mut down = String::new();
    let mut in_down = false;

    for line in content.lines() {
        let trimmed = line.trim().to_lowercase();
        if trimmed.starts_with("-- down") {
            in_down = true;
            continue;
        }
        if in_down {
            down.push_str(line);
            down.push('\n');
        } else {
            up.push_str(line);
            up.push('\n');
        }
    }

    (up.trim().to_string(), down.trim().to_string())
}

/// Generate a new migration file
pub fn generate_migration(dir: &Path, name: &str) -> Result<String> {
    std::fs::create_dir_all(dir)?;

    let timestamp = chrono::Utc::now().format("%Y%m%d%H%M%S");
    let filename = format!("{}_{}.sql", timestamp, name);
    let path = dir.join(&filename);

    let content = format!(
        r#"-- Migration: {}
-- Created at: {}

-- UP


-- DOWN

"#,
        name,
        chrono::Utc::now().to_rfc3339()
    );

    std::fs::write(&path, content)?;
    tracing::info!("Created migration: {}", filename);
    Ok(filename)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_migration_filename() {
        let result = parse_migration_filename("20240101120000_create_users.sql");
        assert_eq!(
            result,
            Some(("20240101120000".to_string(), "create_users".to_string()))
        );

        let result = parse_migration_filename("invalid.sql");
        assert_eq!(result, None);
    }

    #[test]
    fn test_parse_migration_content() {
        let content = r#"
-- Migration
CREATE TABLE users (id INT);

-- DOWN
DROP TABLE users;
"#;
        let (up, down) = parse_migration_content(content);
        assert!(up.contains("CREATE TABLE users"));
        assert!(down.contains("DROP TABLE users"));
    }

    #[test]
    fn test_parse_migration_content_no_down() {
        let content = "CREATE TABLE users (id INT);";
        let (up, down) = parse_migration_content(content);
        assert!(up.contains("CREATE TABLE"));
        assert!(down.is_empty());
    }
}
