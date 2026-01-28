use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;
use std::process::Command;

#[derive(Parser, Debug)]
pub struct DocsCommand {
    #[command(subcommand)]
    pub command: Option<DocsSubcommand>,
}

#[derive(Subcommand, Debug)]
pub enum DocsSubcommand {
    /// Generate Rust API documentation
    Api {
        /// Open documentation in browser after building
        #[arg(long)]
        open: bool,
        /// Include private items
        #[arg(long)]
        private: bool,
    },
    /// Generate route documentation
    Routes,
    /// Generate OpenAPI documentation (requires oapi feature)
    Openapi {
        /// Output file path
        #[arg(short, long, default_value = "openapi.json")]
        output: String,
    },
}

impl DocsCommand {
    pub async fn execute(&self) -> Result<()> {
        match &self.command {
            Some(DocsSubcommand::Api { open, private }) => self.generate_api_docs(*open, *private).await,
            Some(DocsSubcommand::Routes) => self.generate_route_docs().await,
            Some(DocsSubcommand::Openapi { output }) => self.generate_openapi_docs(output).await,
            None => {
                // Default: show help
                println!("{} Documentation commands:", "→".cyan());
                println!();
                println!("  {} {}", "tenon docs api".cyan(), "# Generate Rust API docs".dimmed());
                println!("  {} {}", "tenon docs routes".cyan(), "# List all routes".dimmed());
                println!("  {} {}", "tenon docs openapi".cyan(), "# Generate OpenAPI spec".dimmed());
                println!();
                println!("{} Use --help for more options", "ℹ".dimmed());
                Ok(())
            }
        }
    }

    async fn generate_api_docs(&self, open: bool, private: bool) -> Result<()> {
        println!("{} Generating API documentation...", "→".cyan());

        let mut cmd = Command::new("cargo");
        cmd.arg("doc");
        
        if !open {
            cmd.arg("--no-deps");
        }
        
        if private {
            cmd.arg("--document-private-items");
        }

        if open {
            cmd.arg("--open");
        }

        let status = cmd.status()?;

        if status.success() {
            println!("{} Documentation generated successfully", "✓".green());
            if !open {
                println!("{} Open with: cargo doc --open", "ℹ".dimmed());
            }
        } else {
            anyhow::bail!("Documentation generation failed");
        }

        Ok(())
    }

    async fn generate_route_docs(&self) -> Result<()> {
        println!("{} Generating route documentation...", "→".cyan());
        println!();
        
        // Scan controllers directory
        let controllers_dir = std::path::Path::new("src/controllers");
        if !controllers_dir.exists() {
            println!("{} No controllers directory found", "ℹ".yellow());
            return Ok(());
        }

        let mut total_routes = 0;

        for entry in std::fs::read_dir(controllers_dir)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.extension().is_some_and(|ext| ext == "rs") 
                && path.file_name() != Some(std::ffi::OsStr::new("mod.rs")) 
            {
                let controller_name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("unknown");

                // Parse the file for route definitions
                let content = std::fs::read_to_string(&path)?;
                let routes = parse_routes_from_content(&content, controller_name);
                
                if !routes.is_empty() {
                    println!("{} {}", "Controller:".bold(), controller_name.cyan());
                    for route in &routes {
                        println!("  {} {} {}", 
                            format!("{:7}", route.method).green(),
                            route.path.white(),
                            format!("→ {}", route.handler).dimmed()
                        );
                    }
                    println!();
                    total_routes += routes.len();
                }
            }
        }

        if total_routes == 0 {
            println!("{} No routes found", "ℹ".yellow());
        } else {
            println!("{} Total routes: {}", "✓".green(), total_routes);
        }

        Ok(())
    }

    async fn generate_openapi_docs(&self, output: &str) -> Result<()> {
        println!("{} Generating OpenAPI documentation...", "→".cyan());
        println!("{} Writing to: {}", "  ".dimmed(), output.cyan());
        
        // Check if oapi feature is enabled
        let cargo_toml = std::fs::read_to_string("Cargo.toml")?;
        if !cargo_toml.contains("oapi") {
            println!("{} OpenAPI feature not detected in Cargo.toml", "⚠".yellow());
            println!("{} Add 'oapi' feature to your tenon dependency:", "ℹ".dimmed());
            println!("  {} tenon = {{ ..., features = [\"oapi\"] }}", "".dimmed());
            return Ok(());
        }

        // Run the project with a special flag to export OpenAPI
        let status = Command::new("cargo")
            .args(["run", "--", "--export-openapi", output])
            .status()?;

        if status.success() {
            println!("{} OpenAPI spec written to: {}", "✓".green(), output);
        } else {
            println!("{} OpenAPI generation requires your app to support --export-openapi", "ℹ".yellow());
            println!("{} See documentation for setup instructions", "  ".dimmed());
        }

        Ok(())
    }
}

/// Route information
struct RouteInfo {
    method: String,
    path: String,
    handler: String,
}

/// Parse routes from controller file content
fn parse_routes_from_content(content: &str, controller_name: &str) -> Vec<RouteInfo> {
    let mut routes = Vec::new();
    
    // Look for common route patterns
    // Pattern 1: Router::with_path("...").get(handler)
    // Pattern 2: .push(Router::with_path("..."))
    // Pattern 3: #[handler] functions
    
    let base_path = format!("/{}", controller_name);
    
    // Simple heuristic: look for handler functions and common route methods
    for line in content.lines() {
        let line = line.trim();
        
        // Look for route method calls
        if let Some(route) = parse_route_line(line, &base_path) {
            routes.push(route);
        }
        
        // Look for handler attributes
        if line.contains("#[handler]") {
            // The next non-empty line should be the function definition
            // For now, we note we found a handler
        }
    }
    
    // If we couldn't parse specific routes, add RESTful defaults
    if routes.is_empty() && content.contains("#[handler]") {
        // Default RESTful routes for this controller
        routes.push(RouteInfo { method: "GET".into(), path: base_path.clone(), handler: "index".into() });
        routes.push(RouteInfo { method: "POST".into(), path: base_path.clone(), handler: "create".into() });
        routes.push(RouteInfo { method: "GET".into(), path: format!("{}/:id", base_path), handler: "show".into() });
        routes.push(RouteInfo { method: "PUT".into(), path: format!("{}/:id", base_path), handler: "update".into() });
        routes.push(RouteInfo { method: "DELETE".into(), path: format!("{}/:id", base_path), handler: "destroy".into() });
    }
    
    routes
}

/// Parse a single line for route information
fn parse_route_line(line: &str, base_path: &str) -> Option<RouteInfo> {
    // Pattern: .get(handler_name)
    for (method, pattern) in [
        ("GET", ".get("),
        ("POST", ".post("),
        ("PUT", ".put("),
        ("PATCH", ".patch("),
        ("DELETE", ".delete("),
        ("HEAD", ".head("),
        ("OPTIONS", ".options("),
    ] {
        if let Some(pos) = line.find(pattern) {
            let rest = &line[pos + pattern.len()..];
            if let Some(end) = rest.find(')') {
                let handler = rest[..end].trim();
                
                // Try to extract path from Router::with_path
                let path = if line.contains("with_path(\"") {
                    extract_path_from_line(line, base_path)
                } else {
                    base_path.to_string()
                };
                
                return Some(RouteInfo {
                    method: method.to_string(),
                    path,
                    handler: handler.to_string(),
                });
            }
        }
    }
    
    None
}

/// Extract path from Router::with_path("...")
fn extract_path_from_line(line: &str, base_path: &str) -> String {
    if let Some(start) = line.find("with_path(\"") {
        let rest = &line[start + 11..];
        if let Some(end) = rest.find("\"") {
            let path_segment = &rest[..end];
            if path_segment.starts_with('/') {
                return path_segment.to_string();
            } else if path_segment.starts_with('<') {
                return format!("{}/:id", base_path);
            } else {
                return format!("{}/{}", base_path, path_segment);
            }
        }
    }
    base_path.to_string()
}