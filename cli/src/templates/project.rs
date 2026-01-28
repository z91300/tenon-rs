//! Project template generator

use anyhow::Result;
use colored::Colorize;
use handlebars::{Handlebars, handlebars_helper};
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};

pub struct ProjectTemplate {
    pub name: String,
    pub db_provider: DbProvider,
    #[allow(dead_code)]
    handlebars: Handlebars<'static>,
}

#[derive(Clone, Debug, clap::ValueEnum)]
#[clap(rename_all = "lowercase")]
pub enum DbProvider {
    Postgres,
    Mysql,
    Sqlite,
}

impl DbProvider {
    #[allow(dead_code)]
    pub fn seaorm_feature(&self) -> &'static str {
        match self {
            DbProvider::Postgres => "sqlx-postgres",
            DbProvider::Mysql => "sqlx-mysql",
            DbProvider::Sqlite => "sqlx-sqlite",
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            DbProvider::Postgres => "postgres",
            DbProvider::Mysql => "mysql",
            DbProvider::Sqlite => "sqlite",
        }
    }
}

// Helper for equality comparison in templates
handlebars_helper!(eq: |a: str, b: str| a == b);

impl ProjectTemplate {
    pub fn new(name: String, db_provider: DbProvider) -> Result<Self> {
        let mut handlebars = Handlebars::new();
        handlebars.register_helper("eq", Box::new(eq));
        Ok(Self { name, db_provider, handlebars })
    }

    pub fn create(&mut self) -> Result<()> {
        println!("{} Creating new Tenon project: {}", "✓".green(), self.name.cyan());
        
        let project_path = PathBuf::from(&self.name);
        
        self.create_directories(&project_path)?;
        self.create_config_files(&project_path)?;
        self.create_source_files(&project_path)?;
        self.create_other_files(&project_path)?;
        
        println!();
        println!("{}", "Your Tenon project is ready!".green().bold());
        println!();
        println!("{}", "Next steps:".bold().white());
        println!("  {} {}", "cd".cyan(), self.name.cyan());
        println!("  {} {}", "tenon start".cyan(), "# Start the development server".dimmed());
        println!("  {} {}", "tenon db migrate".cyan(), "# Run database migrations".dimmed());
        println!();
        
        Ok(())
    }

    #[allow(dead_code)]
    fn context(&self) -> serde_json::Value {
        json!({
            "name": self.name,
            "db_provider": self.db_provider.as_str(),
            "db_feature": self.db_provider.seaorm_feature(),
        })
    }

    #[allow(dead_code)]
    fn render(&mut self, template: &str) -> Result<String> {
        Ok(self.handlebars.render_template(template, &self.context())?)
    }

    fn create_directories(&self, project_path: &Path) -> Result<()> {
        println!("{} Creating directories...", "  →".dimmed());
        
        let dirs = [
            "src/controllers", "src/models/_entities", "src/views",
            "src/tasks", "src/workers", "src/mailers",
            "config", "migrations", "tests",
        ];

        for dir in &dirs {
            fs::create_dir_all(project_path.join(dir))?;
        }
        Ok(())
    }

    fn create_config_files(&mut self, project_path: &Path) -> Result<()> {
        println!("{} Creating configuration files...", "  →".dimmed());
        
        // base.yaml (static, no templating needed)
        fs::write(project_path.join("config/base.yaml"), r#"# Base configuration
server:
  host: 0.0.0.0
  port: 3000

logger:
  enable: true
  level: info
  format: compact

workers:
  mode: async
  max_retries: 3
"#)?;

        // development.yaml
        let dev_yaml = match self.db_provider {
            DbProvider::Postgres => format!(r#"# Development configuration
logger:
  level: debug
  pretty_backtrace: true

database:
  url: postgres://postgres:postgres@localhost/{}_development
  max_connections: 10
  enable_logging: true

server:
  middlewares:
    cors:
      enable: true
      allow_origins:
        - "*"
"#, self.name),
            DbProvider::Mysql => format!(r#"# Development configuration
logger:
  level: debug
  pretty_backtrace: true

database:
  url: mysql://root:password@localhost/{}_development
  max_connections: 10
  enable_logging: true

server:
  middlewares:
    cors:
      enable: true
      allow_origins:
        - "*"
"#, self.name),
            DbProvider::Sqlite => format!(r#"# Development configuration
logger:
  level: debug
  pretty_backtrace: true

database:
  url: sqlite://./{}_dev.db?mode=rwc
  max_connections: 1
  enable_logging: true

server:
  middlewares:
    cors:
      enable: true
      allow_origins:
        - "*"
"#, self.name),
        };
        fs::write(project_path.join("config/development.yaml"), dev_yaml)?;

        // production.yaml
        let prod_yaml = match self.db_provider {
            DbProvider::Sqlite => format!(r#"# Production configuration
logger:
  level: warn
  format: json

database:
  url: sqlite://./{}.db?mode=rwc
  max_connections: 1
  enable_logging: false

server:
  middlewares:
    compression:
      enable: true
"#, self.name),
            _ => r#"# Production configuration
logger:
  level: warn
  format: json

database:
  # Set via DATABASE_URL environment variable
  max_connections: 25
  min_connections: 5
  enable_logging: false

server:
  middlewares:
    compression:
      enable: true
"#.to_string(),
        };
        fs::write(project_path.join("config/production.yaml"), prod_yaml)?;

        // test.yaml
        fs::write(project_path.join("config/test.yaml"), r#"# Test configuration
logger:
  enable: false

database:
  url: sqlite::memory:
  max_connections: 1
  enable_logging: false
"#)?;

        // .env
        let env_content = match self.db_provider {
            DbProvider::Postgres => format!("TENON_ENV=development\nDATABASE_URL=postgres://postgres:postgres@localhost/{}_development\n", self.name),
            DbProvider::Mysql => format!("TENON_ENV=development\nDATABASE_URL=mysql://root:password@localhost/{}_development\n", self.name),
            DbProvider::Sqlite => format!("TENON_ENV=development\nDATABASE_URL=sqlite://./{}_dev.db?mode=rwc\n", self.name),
        };
        fs::write(project_path.join(".env"), &env_content)?;
        fs::write(project_path.join(".env.example"), &env_content)?;

        // .gitignore
        fs::write(project_path.join(".gitignore"), r#"/target/
.env
.env.local
*.db
*.db-journal
"#)?;

        Ok(())
    }

    fn create_source_files(&mut self, project_path: &Path) -> Result<()> {
        println!("{} Creating source files...", "  →".dimmed());
        
        // Cargo.toml
        let cargo_toml = format!(r#"[package]
name = "{name}"
version = "0.1.0"
edition = "2021"

[dependencies]
# TODO: Replace with crates.io version when published, or use git:
# tenon = {{ git = "https://github.com/user/tenon", features = ["db-{db}", "cache-memory", "oapi"] }}
tenon = {{ path = "/opt/tenon/crates/tenon", features = ["db-{db}", "cache-memory", "oapi"] }}
salvo = {{ version = "0.88" }}  # Required for #[handler] macro
tokio = {{ version = "1", features = ["full"] }}
serde = {{ version = "1", features = ["derive"] }}
serde_json = "1"
tracing = "0.1"
tracing-subscriber = {{ version = "0.3", features = ["env-filter"] }}
anyhow = "1"
"#, name = self.name, db = self.db_provider.as_str());
        fs::write(project_path.join("Cargo.toml"), cargo_toml)?;

        // src/main.rs
        fs::write(project_path.join("src/main.rs"), r#"mod controllers;
mod models;

use salvo::prelude::*;
use tenon::config::load_config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("info".parse().unwrap())
        )
        .init();

    // Load configuration
    let config = load_config()?;
    
    // Initialize database context (optional - uncomment when using database)
    // let ctx = tenon::db::DbAppContext::new(config.clone()).await?;

    // Build router
    let router = Router::new()
        .push(controllers::routes());

    // Start server
    let host = config.server.host.clone();
    let port = config.server.port;
    tracing::info!("🚀 Server starting on http://{}:{}", host, port);

    let acceptor = TcpListener::new((host, port)).bind().await;
    Server::new(acceptor).serve(router).await;
    Ok(())
}
"#)?;

        // src/controllers/mod.rs
        fs::write(project_path.join("src/controllers/mod.rs"), r#"mod health;

use tenon::prelude::*;

pub fn routes() -> Router {
    Router::new()
        .push(health::routes())
}
"#)?;

        // src/controllers/health.rs
        fs::write(project_path.join("src/controllers/health.rs"), r#"use salvo::prelude::*;

pub fn routes() -> Router {
    Router::new()
        .push(Router::with_path("/_ping").get(ping))
        .push(Router::with_path("/_health").get(health))
}

#[handler]
async fn ping() -> &'static str {
    "pong"
}

#[handler]
async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "healthy" }))
}
"#)?;

        // src/models/mod.rs
        fs::write(project_path.join("src/models/mod.rs"), "pub mod _entities;\n")?;
        fs::write(project_path.join("src/models/_entities/mod.rs"), "// Generated entities will be placed here\n")?;

        Ok(())
    }

    fn create_other_files(&mut self, project_path: &Path) -> Result<()> {
        println!("{} Creating other files...", "  →".dimmed());
        
        // README.md
        let readme = format!(r#"# {}

A Tenon web application.

## Getting Started

```bash
# Start development server
tenon start

# Run migrations
tenon db migrate

# Generate code
tenon generate controller <name>
tenon generate model <name>
```

## Configuration

Configuration files are in `config/`:
- `base.yaml` - Shared settings
- `development.yaml` - Development overrides
- `production.yaml` - Production overrides

Environment variables override config files (prefix: `TENON__`).
"#, self.name);
        fs::write(project_path.join("README.md"), readme)?;

        Ok(())
    }
}
