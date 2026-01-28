use anyhow::Result;
use clap::Parser;
use colored::Colorize;

#[derive(Parser, Debug)]
pub struct MiddlewareCommand {
    /// Show middleware configuration
    #[arg(long, short)]
    pub config: bool,
}

impl MiddlewareCommand {
    pub async fn execute(&self) -> Result<()> {
        dotenvy::dotenv().ok();
        let config = tenon_config::load_config()?;

        println!("{}", "Middleware Configuration:".bold());
        println!();

        let middlewares = &config.middlewares;

        // Limit payload
        if let Some(ref lp) = middlewares.limit_payload {
            let status = if lp.enable { "✓".green() } else { "○".dimmed() };
            println!("{} {:<25} max_size: {}", status, "limit_payload".cyan(), lp.max_size);
        }

        // CORS
        if let Some(ref cors) = middlewares.cors {
            let status = if cors.enable { "✓".green() } else { "○".dimmed() };
            println!("{} {:<25} origins: {:?}", status, "cors".cyan(), cors.allow_origins);
        }

        // Compression
        if let Some(ref comp) = middlewares.compression {
            let status = if comp.enable { "✓".green() } else { "○".dimmed() };
            println!("{} {:<25}", status, "compression".cyan());
        }

        // Logger
        if let Some(ref logger) = middlewares.logger {
            let status = if logger.enable { "✓".green() } else { "○".dimmed() };
            println!("{} {:<25}", status, "logger".cyan());
        }

        // Catch panic
        if let Some(ref cp) = middlewares.catch_panic {
            let status = if cp.enable { "✓".green() } else { "○".dimmed() };
            println!("{} {:<25}", status, "catch_panic".cyan());
        }

        // Timeout
        if let Some(ref timeout) = middlewares.timeout {
            let status = if timeout.enable { "✓".green() } else { "○".dimmed() };
            println!("{} {:<25} duration: {}s", status, "timeout".cyan(), timeout.duration_sec);
        }

        // Request ID
        if let Some(ref rid) = middlewares.request_id {
            let status = if rid.enable { "✓".green() } else { "○".dimmed() };
            println!("{} {:<25} header: {}", status, "request_id".cyan(), rid.header_name);
        }

        // Concurrency limiter
        if let Some(ref cl) = middlewares.concurrency_limiter {
            let status = if cl.enable { "✓".green() } else { "○".dimmed() };
            println!("{} {:<25} max: {}", status, "concurrency_limiter".cyan(), cl.max_concurrent);
        }

        // Secure headers
        if let Some(ref sh) = middlewares.secure_headers {
            let status = if sh.enable { "✓".green() } else { "○".dimmed() };
            println!("{} {:<25}", status, "secure_headers".cyan());
        }

        println!();

        Ok(())
    }
}
