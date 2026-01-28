use anyhow::Result;
use clap::{Parser, Subcommand};
use commands::*;

mod commands;
mod templates;

#[derive(Parser)]
#[command(name = "tenon")]
#[command(about = "Tenon - A high-productivity Rust web framework based on Salvo", long_about = None)]
#[command(version = "0.1.0")]
#[command(author = "Tenon Contributors")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new Tenon project
    New(NewCommand),

    /// Start the development server
    Start(StartCommand),

    /// Generate code
    Generate(GenerateCommand),

    /// Database operations
    Db(DbCommand),

    /// Run a task
    Task(TaskCommand),

    /// List all routes
    Routes(RoutesCommand),

    /// Generate documentation
    Docs(DocsCommand),

    /// Run background workers
    Worker(WorkerCommand),

    /// Mailer operations
    Mailer(MailerCommand),

    /// Show middleware stack
    Middleware(MiddlewareCommand),
}

async fn handle_command(command: Commands) -> Result<()> {
    match command {
        Commands::New(cmd) => cmd.execute().await,
        Commands::Start(cmd) => cmd.execute().await,
        Commands::Generate(cmd) => cmd.execute().await,
        Commands::Db(cmd) => cmd.execute().await,
        Commands::Task(cmd) => cmd.execute().await,
        Commands::Routes(cmd) => cmd.execute().await,
        Commands::Docs(cmd) => cmd.execute().await,
        Commands::Worker(cmd) => cmd.execute().await,
        Commands::Mailer(cmd) => cmd.execute().await,
        Commands::Middleware(cmd) => cmd.execute().await,
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    handle_command(cli.command).await
}