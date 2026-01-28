use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;
use std::fs;
use std::path::Path;

#[derive(Subcommand, Debug)]
pub enum GenerateType {
    /// Generate a controller
    Controller { name: String },
    /// Generate a model
    Model { name: String },
    /// Generate a scaffold (controller + model)
    Scaffold { name: String },
    /// Generate a migration
    Migration { name: String },
    /// Generate a worker
    Worker { name: String },
    /// Generate a task
    Task { name: String },
    /// Generate a mailer
    Mailer { name: String },
}

#[derive(Parser, Debug)]
pub struct GenerateCommand {
    #[command(subcommand)]
    pub generate_type: GenerateType,
}

impl GenerateCommand {
    pub async fn execute(&self) -> Result<()> {
        match &self.generate_type {
            GenerateType::Controller { name } => generate_controller(name),
            GenerateType::Model { name } => generate_model(name),
            GenerateType::Scaffold { name } => generate_scaffold(name),
            GenerateType::Migration { name } => generate_migration(name),
            GenerateType::Worker { name } => generate_worker(name),
            GenerateType::Task { name } => generate_task(name),
            GenerateType::Mailer { name } => generate_mailer(name),
        }
    }
}

fn generate_controller(name: &str) -> Result<()> {
    let snake = to_snake_case(name);
    let _pascal = to_pascal_case(name);
    
    let content = format!(r#"use salvo::prelude::*;
use tenon::prelude::*;

pub fn routes() -> Router {{
    Router::with_path("/{snake}")
        .get(index)
        .post(create)
        .push(
            Router::with_path("<id>")
                .get(show)
                .put(update)
                .delete(destroy)
        )
}}

#[handler]
pub async fn index() -> Json<serde_json::Value> {{
    Json(serde_json::json!({{ "message": "List {snake}" }}))
}}

#[handler]
pub async fn show(req: &mut Request) -> Json<serde_json::Value> {{
    let id = req.param::<String>("id").unwrap_or_default();
    Json(serde_json::json!({{ "id": id }}))
}}

#[handler]
pub async fn create() -> Json<serde_json::Value> {{
    Json(serde_json::json!({{ "message": "Created" }}))
}}

#[handler]
pub async fn update(req: &mut Request) -> Json<serde_json::Value> {{
    let id = req.param::<String>("id").unwrap_or_default();
    Json(serde_json::json!({{ "id": id, "message": "Updated" }}))
}}

#[handler]
pub async fn destroy(req: &mut Request) -> Json<serde_json::Value> {{
    let id = req.param::<String>("id").unwrap_or_default();
    Json(serde_json::json!({{ "id": id, "message": "Deleted" }}))
}}
"#);

    write_file(&format!("src/controllers/{}.rs", snake), &content)?;
    append_mod("src/controllers/mod.rs", &snake)?;
    
    println!("{} Generated controller: {}", "✓".green(), snake.cyan());
    println!("{} Add to router: .push({}::routes())", "ℹ".dimmed(), snake);
    Ok(())
}

fn generate_model(name: &str) -> Result<()> {
    let snake = to_snake_case(name);
    let _pascal = to_pascal_case(name);
    
    let content = format!(r#"use sea_orm::entity::prelude::*;
use serde::{{Deserialize, Serialize}};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "{snake}s")]
pub struct Model {{
    #[sea_orm(primary_key)]
    pub id: i32,
    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
}}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {{}}

impl ActiveModelBehavior for ActiveModel {{}}
"#);

    write_file(&format!("src/models/{}.rs", snake), &content)?;
    append_mod("src/models/mod.rs", &snake)?;
    
    println!("{} Generated model: {}", "✓".green(), snake.cyan());
    println!("{} Create migration: tenon generate migration create_{snake}s", "ℹ".dimmed());
    Ok(())
}

fn generate_scaffold(name: &str) -> Result<()> {
    generate_model(name)?;
    generate_controller(name)?;
    println!("{} Scaffold complete for: {}", "✓".green(), name.cyan());
    Ok(())
}

fn generate_migration(name: &str) -> Result<()> {
    let migrations_dir = Path::new("migrations");
    fs::create_dir_all(migrations_dir)?;
    
    let timestamp = chrono::Utc::now().format("%Y%m%d%H%M%S");
    let filename = format!("{}_{}.sql", timestamp, name);
    let path = migrations_dir.join(&filename);
    
    let content = format!(r#"-- Migration: {name}
-- Created at: {}

-- UP


-- DOWN

"#, chrono::Utc::now().to_rfc3339());

    fs::write(&path, content)?;
    println!("{} Generated migration: {}", "✓".green(), filename.cyan());
    Ok(())
}

fn generate_worker(name: &str) -> Result<()> {
    let snake = to_snake_case(name);
    let pascal = to_pascal_case(name);
    
    let content = format!(r#"use tenon::prelude::*;
use tenon::workers::{{Worker, WorkerArgs}};

pub struct {pascal}Worker;

#[async_trait]
impl Worker for {pascal}Worker {{
    fn name(&self) -> &str {{
        "{snake}"
    }}

    async fn perform(&self, args: WorkerArgs) -> Result<()> {{
        tracing::info!("Processing job: {{}}", args.job_id);
        // TODO: Implement worker logic
        Ok(())
    }}
}}
"#);

    write_file(&format!("src/workers/{}.rs", snake), &content)?;
    append_mod("src/workers/mod.rs", &snake)?;
    
    println!("{} Generated worker: {}", "✓".green(), snake.cyan());
    Ok(())
}

fn generate_task(name: &str) -> Result<()> {
    let snake = to_snake_case(name);
    let pascal = to_pascal_case(name);
    
    let content = format!(r#"use tenon::prelude::*;

pub struct {pascal}Task;

#[async_trait]
impl CliTask for {pascal}Task {{
    fn name(&self) -> &str {{
        "{snake}"
    }}

    fn description(&self) -> &str {{
        "TODO: Add description for {snake} task"
    }}

    async fn run(&self, args: Vec<String>) -> Result<()> {{
        tracing::info!("Running task: {snake}");
        if !args.is_empty() {{
            tracing::info!("Arguments: {{:?}}", args);
        }}
        // TODO: Implement task logic
        Ok(())
    }}
}}

/// Register this task with the registry
pub fn register(registry: &mut TaskRegistry) {{
    registry.register({pascal}Task);
}}
"#);

    write_file(&format!("src/tasks/{}.rs", snake), &content)?;
    append_mod("src/tasks/mod.rs", &snake)?;
    
    println!("{} Generated task: {}", "✓".green(), snake.cyan());
    println!("{} Run with: tenon task run {snake}", "ℹ".dimmed());
    println!("{} Don't forget to register in src/tasks/mod.rs", "ℹ".dimmed());
    Ok(())
}

fn generate_mailer(name: &str) -> Result<()> {
    let snake = to_snake_case(name);
    let pascal = to_pascal_case(name);
    
    let content = format!(r#"use tenon::mailers::{{EmailDelivery, Mailer}};
use tenon::prelude::*;

pub struct {pascal}Mailer;

impl {pascal}Mailer {{
    pub fn welcome(to: &str, name: &str) -> EmailDelivery {{
        EmailDelivery {{
            to: to.to_string(),
            subject: "Welcome!".to_string(),
            html_body: format!("<h1>Welcome, {{}}!</h1>", name),
            text_body: format!("Welcome, {{}}!", name),
        }}
    }}
}}
"#);

    write_file(&format!("src/mailers/{}.rs", snake), &content)?;
    append_mod("src/mailers/mod.rs", &snake)?;
    
    println!("{} Generated mailer: {}", "✓".green(), snake.cyan());
    Ok(())
}

// Helper functions
fn write_file(path: &str, content: &str) -> Result<()> {
    if let Some(parent) = Path::new(path).parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)?;
    Ok(())
}

fn append_mod(mod_path: &str, name: &str) -> Result<()> {
    let line = format!("pub mod {};\n", name);
    if Path::new(mod_path).exists() {
        let content = fs::read_to_string(mod_path)?;
        if !content.contains(&line) {
            fs::write(mod_path, format!("{}{}", content, line))?;
        }
    } else {
        fs::write(mod_path, line)?;
    }
    Ok(())
}

/// Convert a string to snake_case
/// 
/// Handles edge cases like:
/// - "XMLParser" -> "xml_parser" (not "x_m_l_parser")
/// - "HTTPSConnection" -> "https_connection"
/// - "MyHTTPServer" -> "my_http_server"
/// - "UserID" -> "user_id"
fn to_snake_case(s: &str) -> String {
    let mut result = String::new();
    let chars: Vec<char> = s.chars().collect();
    
    for (i, &c) in chars.iter().enumerate() {
        if c.is_uppercase() {
            // Check if we need to add underscore
            if i > 0 {
                let prev = chars[i - 1];
                // Add underscore if previous char is lowercase
                // OR if we're at the start of a new word after an acronym
                // (current is uppercase, previous is uppercase, next is lowercase)
                if prev.is_lowercase() {
                    result.push('_');
                } else if i + 1 < chars.len() {
                    let next = chars[i + 1];
                    if next.is_lowercase() && prev.is_uppercase() {
                        result.push('_');
                    }
                }
            }
            result.push(c.to_lowercase().next().unwrap());
        } else {
            result.push(c);
        }
    }
    
    result
}

fn to_pascal_case(s: &str) -> String {
    s.split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(c) => c.to_uppercase().chain(chars).collect(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_snake_case_simple() {
        assert_eq!(to_snake_case("HelloWorld"), "hello_world");
        assert_eq!(to_snake_case("UserController"), "user_controller");
        assert_eq!(to_snake_case("MyApp"), "my_app");
    }

    #[test]
    fn test_to_snake_case_acronyms() {
        assert_eq!(to_snake_case("XMLParser"), "xml_parser");
        assert_eq!(to_snake_case("HTTPSConnection"), "https_connection");
        assert_eq!(to_snake_case("MyHTTPServer"), "my_http_server");
        assert_eq!(to_snake_case("UserID"), "user_id");
        assert_eq!(to_snake_case("HTMLElement"), "html_element");
    }

    #[test]
    fn test_to_snake_case_edge_cases() {
        assert_eq!(to_snake_case("A"), "a");
        assert_eq!(to_snake_case("AB"), "ab");
        assert_eq!(to_snake_case("ABC"), "abc");
        assert_eq!(to_snake_case("already_snake"), "already_snake");
        assert_eq!(to_snake_case("lowercase"), "lowercase");
    }

    #[test]
    fn test_to_pascal_case() {
        assert_eq!(to_pascal_case("hello_world"), "HelloWorld");
        assert_eq!(to_pascal_case("user_controller"), "UserController");
        assert_eq!(to_pascal_case("my_app"), "MyApp");
    }
}
