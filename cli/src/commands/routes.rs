use anyhow::Result;
use clap::Parser;
use colored::Colorize;
use std::fs;
use std::path::Path;

#[derive(Parser, Debug)]
pub struct RoutesCommand {
    /// Show verbose output with handler details
    #[arg(short, long)]
    pub verbose: bool,
}

impl RoutesCommand {
    pub async fn execute(&self) -> Result<()> {
        println!("{} Application Routes", "→".cyan());
        println!();
        
        let controllers_dir = Path::new("src/controllers");
        if !controllers_dir.exists() {
            println!("{} No controllers directory found (src/controllers/)", "ℹ".yellow());
            println!("{} Generate a controller: tenon generate controller <name>", "  ".dimmed());
            return Ok(());
        }
        
        let mut total_routes = 0;
        let mut controllers_found = Vec::new();

        // Collect all controller files
        for entry in fs::read_dir(controllers_dir)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.extension().is_some_and(|ext| ext == "rs") 
                && path.file_name() != Some(std::ffi::OsStr::new("mod.rs")) 
            {
                controllers_found.push(path);
            }
        }

        // Sort controllers alphabetically
        controllers_found.sort();

        for path in controllers_found {
            let controller_name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("unknown");

            let content = fs::read_to_string(&path)?;
            let routes = parse_routes_from_file(&content, controller_name);
            
            if !routes.is_empty() {
                println!("{} {}", "Controller:".bold(), controller_name.cyan());
                for route in &routes {
                    let method_colored = match route.method.as_str() {
                        "GET" => route.method.green(),
                        "POST" => route.method.yellow(),
                        "PUT" | "PATCH" => route.method.blue(),
                        "DELETE" => route.method.red(),
                        _ => route.method.white(),
                    };
                    
                    if self.verbose {
                        println!("  {:7} {:30} → {}", 
                            method_colored,
                            route.path.white(),
                            route.handler.dimmed()
                        );
                    } else {
                        println!("  {:7} {}", method_colored, route.path.white());
                    }
                }
                println!();
                total_routes += routes.len();
            }
        }

        if total_routes == 0 {
            println!("{} No routes found in controllers", "ℹ".yellow());
            println!("{} Make sure your controllers use #[handler] attribute", "  ".dimmed());
        } else {
            println!("{}", "─".repeat(40).dimmed());
            println!("{} Total: {} routes", "✓".green(), total_routes.to_string().bold());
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
fn parse_routes_from_file(content: &str, controller_name: &str) -> Vec<RouteInfo> {
    let mut routes = Vec::new();
    let base_path = format!("/{}", controller_name);
    
    let lines: Vec<&str> = content.lines().collect();
    
    // Track router path context
    let mut current_path = base_path.clone();
    
    for line in lines.iter() {
        let line = line.trim();
        
        // Look for Router::with_path(...) to understand path structure
        if line.contains("Router::with_path(") || line.contains("Router::new()") {
            if let Some(path) = extract_router_path(line) {
                if path.starts_with('/') {
                    current_path = path;
                } else if path.starts_with('<') || path.starts_with(':') {
                    // Parameter path - use :param format
                    let param = path.trim_start_matches('<').trim_end_matches('>');
                    current_path = format!("{}/:{}",base_path, param);
                } else if !path.is_empty() {
                    current_path = format!("{}/{}", base_path, path);
                }
            }
        }
        
        // Look for route method calls: .get(handler), .post(handler), etc.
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
                    if !handler.is_empty() && !handler.contains("::") {
                        // Determine the path for this route
                        let route_path = if line.contains("with_path(") {
                            // Inline path specification
                            extract_full_route_path(line, &base_path)
                        } else {
                            current_path.clone()
                        };
                        
                        routes.push(RouteInfo {
                            method: method.to_string(),
                            path: route_path,
                            handler: handler.to_string(),
                        });
                    }
                }
            }
        }
    }
    
    // Deduplicate routes (same method + path)
    routes.sort_by(|a, b| {
        a.path.cmp(&b.path).then(a.method.cmp(&b.method))
    });
    routes.dedup_by(|a, b| a.method == b.method && a.path == b.path);
    
    routes
}

/// Extract path from Router::with_path("...")
fn extract_router_path(line: &str) -> Option<String> {
    if let Some(start) = line.find("with_path(\"") {
        let rest = &line[start + 11..];
        if let Some(end) = rest.find('"') {
            return Some(rest[..end].to_string());
        }
    }
    if line.contains("Router::new()") {
        return Some(String::new());
    }
    None
}

/// Extract full route path from a line containing both with_path and method
fn extract_full_route_path(line: &str, base_path: &str) -> String {
    if let Some(path) = extract_router_path(line) {
        if path.starts_with('/') {
            path
        } else if path.starts_with('<') || path.starts_with(':') {
            let param = path
                .trim_start_matches('<')
                .trim_start_matches(':')
                .trim_end_matches('>');
            format!("{}/:{}",base_path, param)
        } else if path.is_empty() {
            base_path.to_string()
        } else {
            format!("{}/{}", base_path, path)
        }
    } else {
        base_path.to_string()
    }
}