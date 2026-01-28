//! Minimal Tenon Example
//!
//! A simple "Hello World" API with Tenon.

use tenon::prelude::*;

#[handler]
async fn hello() -> &'static str {
    "Hello, World!"
}

#[handler]
async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

#[tokio::main]
async fn main() {
    // Initialize logging
    tenon::init();

    // Build router
    let router = Router::new()
        .get(hello)
        .push(Router::with_path("health").get(health));

    // Start server
    let acceptor = TcpListener::new("127.0.0.1:3000").bind().await;
    println!("Server running at http://127.0.0.1:3000");
    Server::new(acceptor).serve(router).await;
}
