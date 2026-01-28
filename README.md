# Tenon

**It's Like Ruby on Rails, but for Rust.**

Get the same great building experience of Rails, with the incredible performance and safety of Rust.

A high-productivity Rust web framework based on [Salvo](https://salvo.rs), inspired by Rails and [Loco](https://loco.rs).

## Features

- **Convention over Configuration** - Sensible defaults, minimal boilerplate
- **Full-stack** - Controllers, Models, Workers, Mailers, Tasks, Scheduler
- **CLI-driven** - Code generation, migrations, task running
- **Feature-gated** - Only compile what you need
- **Fast** - Built on Salvo for high performance
- **Modular** - Use only the crates you need

## Crate Structure

```
tenon/
├── tenon              # Facade crate (re-exports all features)
├── tenon-core         # Core abstractions (AppContext, Error, Traits)
├── tenon-config       # Configuration management
├── tenon-db           # Database/ORM (SeaORM)
├── tenon-cache        # Cache (Memory/Redis)
├── tenon-storage      # File storage (Local/S3)
├── tenon-auth         # Authentication (JWT/Session)
├── tenon-oauth2       # OAuth2 client
├── tenon-mailer       # Email (SMTP)
├── tenon-workers      # Background jobs
├── tenon-scheduler    # Cron scheduling
├── tenon-testing      # Testing utilities
├── tenon-macros       # Procedural macros
└── tenon-cli          # CLI tool
```

## Quick Start

```bash
# Install CLI
cargo install tenon-cli

# Create new project
tenon new myapp --db postgres

# Start development server
cd myapp
tenon start
```

## Feature Flags

```toml
[dependencies]
tenon = { version = "0.1", features = ["db-postgres", "cache-memory", "auth"] }
```

| Feature | Description |
|---------|-------------|
| `db-postgres` | PostgreSQL support |
| `db-mysql` | MySQL support |
| `db-sqlite` | SQLite support |
| `cache-memory` | In-memory cache (moka) |
| `cache-redis` | Redis cache |
| `storage-local` | Local filesystem storage |
| `storage-s3` | S3 storage |
| `workers-memory` | In-memory job queue |
| `workers-redis` | Redis job queue |
| `auth` | JWT/Session authentication |
| `oauth2` | OAuth2 support |
| `mailer` | Email support |
| `scheduler` | Cron scheduler |
| `oapi` | OpenAPI docs |
| `full` | All features |

## CLI Commands

```bash
tenon new <name>              # Create new project
tenon start                   # Start server
tenon generate controller <n> # Generate controller
tenon generate model <n>      # Generate model
tenon generate scaffold <n>   # Generate model + controller
tenon generate migration <n>  # Generate migration
tenon generate worker <n>     # Generate worker
tenon generate task <n>       # Generate task
tenon generate mailer <n>     # Generate mailer
tenon db migrate              # Run migrations
tenon db rollback             # Rollback migration
tenon db status               # Show migration status
tenon routes                  # List routes
tenon task <name>             # Run task
```

## Configuration

Layered configuration with priority: `base.yaml` < `{env}.yaml` < environment variables

```yaml
# config/development.yaml
server:
  port: 3000

database:
  url: postgres://localhost/myapp_dev

# Custom settings
settings:
  stripe:
    api_key: sk_test_xxx
```

Access custom settings:

```rust
use tenon::prelude::*;

let api_key: String = config.get_setting("stripe.api_key")?;
```

Environment variable override: `TENON__SERVER__PORT=8080`

## Project Structure

```
myapp/
├── config/
│   ├── base.yaml
│   ├── development.yaml
│   └── production.yaml
├── migrations/
├── src/
│   ├── controllers/
│   ├── models/
│   ├── workers/
│   ├── tasks/
│   ├── mailers/
│   ├── app.rs
│   └── main.rs
└── Cargo.toml
```

## Example: Simple API

```rust
use tenon::prelude::*;

#[handler]
async fn list_users(depot: &mut Depot) -> Result<Json<Vec<User>>> {
    let ctx = depot.obtain::<DbAppContext>().unwrap();
    let users = User::find().all(ctx.db()).await?;
    Ok(Json(users))
}

#[handler]
async fn create_user(req: &mut Request, depot: &mut Depot) -> Result<Json<User>> {
    let ctx = depot.obtain::<DbAppContext>().unwrap();
    let input: CreateUserInput = req.parse_json().await?;
    let user = User::create(input).insert(ctx.db()).await?;
    Ok(Json(user))
}

fn main() {
    tenon::init();
    
    let router = Router::new()
        .push(Router::with_path("users")
            .get(list_users)
            .post(create_user));
    
    // Start server...
}
```

## Example: Background Worker

```rust
use tenon::prelude::*;
use tenon::workers::{Worker, WorkerContext, enqueue};

#[derive(Serialize, Deserialize)]
struct SendEmailArgs {
    to: String,
    subject: String,
    body: String,
}

struct SendEmailWorker;

#[async_trait]
impl Worker for SendEmailWorker {
    type Args = SendEmailArgs;
    
    fn name() -> &'static str {
        "send_email"
    }
    
    async fn perform(&self, ctx: WorkerContext, args: Self::Args) -> Result<()> {
        // Send email...
        Ok(())
    }
}

// Enqueue a job
let job = enqueue::<SendEmailWorker>(SendEmailArgs {
    to: "user@example.com".into(),
    subject: "Welcome!".into(),
    body: "Hello...".into(),
})?;
queue.push(job).await?;
```

## Example: Authentication

```rust
use tenon::auth::{JwtAuth, hash_password, verify_password, UserClaims};

// Hash password on signup
let hash = hash_password("user_password")?;

// Verify on login
let valid = verify_password("user_password", &hash)?;

// Generate JWT tokens
let jwt = JwtAuth::from_secret("your-secret-key")?;
let claims = UserClaims::new("user123")
    .email("user@example.com")
    .role("admin");
let tokens = jwt.generate_tokens(&claims)?;

// Verify token
let claims = jwt.verify_access_token(&tokens.access_token)?;
```

## License

MIT OR Apache-2.0
