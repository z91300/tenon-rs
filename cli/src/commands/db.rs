use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;
use std::path::Path;
use tenon_config::load_config;
use tenon_db::{DbAppContext, Migrator, generate_migration};

#[derive(Parser, Debug)]
pub struct DbCommand {
    #[command(subcommand)]
    pub command: DbCommands,
}

#[derive(Subcommand, Debug)]
pub enum DbCommands {
    /// Create a new database
    Create,
    /// Drop the database
    Drop,
    /// Run database migrations
    Migrate,
    /// Rollback the last migration
    Rollback,
    /// Reset the database (drop, create, migrate)
    Reset,
    /// Show migration status
    Status,
    /// Create a new migration file
    CreateMigration {
        /// Migration name
        name: String,
    },
    /// Generate entity files from database
    Entity {
        /// Output directory (default: src/models/_entities)
        #[arg(short, long, default_value = "src/models/_entities")]
        output: String,
    },
    /// Seed the database with sample data
    Seed,
}

impl DbCommand {
    pub async fn execute(&self) -> Result<()> {
        match &self.command {
            DbCommands::Create => self.create_db().await,
            DbCommands::Drop => self.drop_db().await,
            DbCommands::Migrate => self.migrate().await,
            DbCommands::Rollback => self.rollback().await,
            DbCommands::Reset => self.reset().await,
            DbCommands::Status => self.status().await,
            DbCommands::CreateMigration { name } => self.create_migration(name).await,
            DbCommands::Entity { output } => self.generate_entity(output).await,
            DbCommands::Seed => self.seed().await,
        }
    }

    async fn create_db(&self) -> Result<()> {
        println!("{} Creating database...", "→".cyan());
        // TODO: Implement database creation based on URL
        println!("{} Database creation requires manual setup for now", "ℹ".yellow());
        Ok(())
    }

    async fn drop_db(&self) -> Result<()> {
        println!("{} Dropping database...", "→".cyan());
        println!("{} Database drop requires manual action for safety", "ℹ".yellow());
        Ok(())
    }

    async fn migrate(&self) -> Result<()> {
        println!("{} Running migrations...", "→".cyan());

        let migrations_dir = Path::new("migrations");
        if !migrations_dir.exists() {
            println!("{} No migrations directory found", "ℹ".yellow());
            return Ok(());
        }

        // Load config and connect
        dotenvy::dotenv().ok();
        let config = load_config()?;
        let ctx = DbAppContext::new(config).await?;

        let migrator = Migrator::load_from_dir(migrations_dir)?;
        let ran = migrator.migrate(ctx.db()).await?;

        if ran.is_empty() {
            println!("{} No pending migrations", "✓".green());
        } else {
            for v in &ran {
                println!("{} Applied: {}", "✓".green(), v);
            }
            println!("{} {} migration(s) applied", "✓".green(), ran.len());
        }

        Ok(())
    }

    async fn rollback(&self) -> Result<()> {
        println!("{} Rolling back last migration...", "→".cyan());

        let migrations_dir = Path::new("migrations");
        dotenvy::dotenv().ok();
        let config = load_config()?;
        let ctx = DbAppContext::new(config).await?;

        let migrator = Migrator::load_from_dir(migrations_dir)?;
        match migrator.rollback(ctx.db()).await? {
            Some(v) => println!("{} Rolled back: {}", "✓".green(), v),
            None => println!("{} No migrations to rollback", "ℹ".yellow()),
        }

        Ok(())
    }

    async fn reset(&self) -> Result<()> {
        println!("{} Resetting database...", "→".cyan());
        self.drop_db().await?;
        self.create_db().await?;
        self.migrate().await?;
        println!("{} Database reset complete", "✓".green());
        Ok(())
    }

    async fn status(&self) -> Result<()> {
        println!("{} Migration status:", "→".cyan());

        let migrations_dir = Path::new("migrations");
        if !migrations_dir.exists() {
            println!("{} No migrations directory found", "ℹ".yellow());
            return Ok(());
        }

        dotenvy::dotenv().ok();
        let config = load_config()?;
        let ctx = DbAppContext::new(config).await?;

        let migrator = Migrator::load_from_dir(migrations_dir)?;
        let status = migrator.status(ctx.db()).await?;

        if status.is_empty() {
            println!("{} No migrations found", "ℹ".yellow());
        } else {
            for (version, name, applied) in status {
                let mark = if applied { "✓".green() } else { "○".dimmed() };
                let state = if applied { "applied".green() } else { "pending".yellow() };
                println!("  {} {} - {} [{}]", mark, version, name, state);
            }
        }

        Ok(())
    }

    async fn create_migration(&self, name: &str) -> Result<()> {
        let migrations_dir = Path::new("migrations");
        let filename = generate_migration(migrations_dir, name)?;
        println!("{} Created migration: {}", "✓".green(), filename.cyan());
        println!("{} Edit the file to add your SQL", "ℹ".dimmed());
        Ok(())
    }

    async fn seed(&self) -> Result<()> {
        println!("{} Seeding database...", "→".cyan());
        println!("{} Implement seeds in src/tasks/seed.rs", "ℹ".yellow());
        Ok(())
    }

    async fn generate_entity(&self, output: &str) -> Result<()> {
        println!("{} Generating entities to {}...", "→".cyan(), output.cyan());

        dotenvy::dotenv().ok();
        let db_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| {
                let config = load_config().expect("Failed to load config");
                config.database.url.clone()
            });

        // Create output directory
        std::fs::create_dir_all(output)?;

        // Run sea-orm-cli generate entity
        let status = std::process::Command::new("sea-orm-cli")
            .args([
                "generate", "entity",
                "-u", &db_url,
                "-o", output,
                "--with-serde", "both",
                "--date-time-crate", "chrono",
            ])
            .status();

        match status {
            Ok(s) if s.success() => {
                println!("{} Entities generated successfully", "✓".green());
                println!("{} Files written to: {}", "  →".dimmed(), output);
            }
            Ok(_) => {
                println!("{} sea-orm-cli failed", "✗".red());
                println!("{} Make sure sea-orm-cli is installed: cargo install sea-orm-cli", "ℹ".yellow());
            }
            Err(_) => {
                println!("{} sea-orm-cli not found", "✗".red());
                println!("{} Install it with: cargo install sea-orm-cli", "ℹ".yellow());
            }
        }

        Ok(())
    }
}
