//! API-Only Tenon Example
//!
//! A REST API with authentication and caching.

use tenon::prelude::*;
use tenon::auth::{JwtAuth, hash_password, UserClaims};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

// ============ Models ============

#[derive(Debug, Clone, Serialize, Deserialize)]
struct User {
    id: String,
    email: String,
    name: String,
}

#[derive(Debug, Deserialize)]
struct LoginRequest {
    email: String,
    password: String,
}

#[derive(Debug, Serialize)]
struct LoginResponse {
    access_token: String,
    token_type: String,
    expires_in: i64,
}

#[derive(Debug, Deserialize)]
struct CreateUserRequest {
    email: String,
    name: String,
    password: String,
}

// ============ State ============

/// Application state shared across handlers
#[derive(Clone)]
struct AppState {
    jwt: Arc<JwtAuth>,
}

// ============ Handlers ============

#[handler]
async fn login(req: &mut Request, depot: &mut Depot) -> Result<Json<LoginResponse>> {
    let state = depot.get::<AppState>("state")
        .map_err(|_| AppError::Internal("State not configured".into()))?
        .clone();
    
    let input: LoginRequest = req.parse_json().await
        .map_err(|_| AppError::bad_request("Invalid JSON"))?;

    // In a real app, you'd verify against the database
    if input.email == "admin@example.com" && input.password == "password" {
        let claims = UserClaims::new("user_1")
            .email(&input.email)
            .role("admin");
        
        let tokens = state.jwt.generate_tokens(&claims)?;
        
        Ok(Json(LoginResponse {
            access_token: tokens.access_token,
            token_type: tokens.token_type,
            expires_in: tokens.expires_in,
        }))
    } else {
        Err(AppError::Unauthorized)
    }
}

#[handler]
async fn get_users() -> Json<Vec<User>> {
    // Mock data - in real app, fetch from database
    Json(vec![
        User {
            id: "1".into(),
            email: "alice@example.com".into(),
            name: "Alice".into(),
        },
        User {
            id: "2".into(),
            email: "bob@example.com".into(),
            name: "Bob".into(),
        },
    ])
}

#[handler]
async fn create_user(req: &mut Request) -> Result<Json<User>> {
    let input: CreateUserRequest = req.parse_json().await
        .map_err(|_| AppError::bad_request("Invalid JSON"))?;

    // Hash password (would be stored in database)
    let _password_hash = hash_password(&input.password)?;

    let user = User {
        id: uuid::Uuid::new_v4().to_string(),
        email: input.email,
        name: input.name,
    };

    Ok(Json(user))
}

#[handler]
async fn get_user(req: &mut Request) -> Result<Json<User>> {
    let id = req.param::<String>("id").unwrap_or_default();
    
    // Mock data - in real app, fetch from database
    if id == "1" {
        Ok(Json(User {
            id: "1".into(),
            email: "alice@example.com".into(),
            name: "Alice".into(),
        }))
    } else {
        Err(AppError::not_found("User not found"))
    }
}

// ============ State Injection Middleware ============

struct InjectState {
    state: AppState,
}

impl InjectState {
    fn new(state: AppState) -> Self {
        Self { state }
    }
}

#[handler]
impl InjectState {
    async fn handle(
        &self, 
        req: &mut Request, 
        depot: &mut Depot, 
        res: &mut Response, 
        ctrl: &mut FlowCtrl
    ) {
        depot.insert("state", self.state.clone());
        ctrl.call_next(req, depot, res).await;
    }
}

// ============ Main ============

#[tokio::main]
async fn main() {
    tenon::init();

    // Initialize JWT auth
    let jwt = Arc::new(
        JwtAuth::from_secret("your-super-secret-key-change-in-production")
            .expect("Failed to create JWT auth")
    );

    let state = AppState { jwt };

    // Build router
    let router = Router::new()
        .hoop(InjectState::new(state))
        .push(Router::with_path("auth/login").post(login))
        .push(
            Router::with_path("users")
                .get(get_users)
                .post(create_user)
                .push(Router::with_path("<id>").get(get_user))
        );

    // Start server
    let acceptor = TcpListener::new("127.0.0.1:3000").bind().await;
    println!("API server running at http://127.0.0.1:3000");
    println!("Try: POST /auth/login with {{\"email\": \"admin@example.com\", \"password\": \"password\"}}");
    Server::new(acceptor).serve(router).await;
}
