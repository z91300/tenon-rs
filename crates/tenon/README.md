# tenon

Tenon Web 框架的主入口 crate，提供统一的 API 访问所有功能模块。

## 功能

Tenon 是一个受 Ruby on Rails 启发的 Rust Web 框架，提供：

- **高性能**: 基于 Salvo 和 Tokio
- **类型安全**: Rust 的强类型保证
- **模块化**: 按需启用功能
- **开发效率**: Rails 风格的约定优于配置

## 安装

```toml
[dependencies]
tenon = { version = "0.1", features = ["full"] }
```

## Feature Flags

| Feature | 描述 |
|---------|------|
| `default` | 默认功能集 |
| `full` | 所有功能 |
| `db-postgres` | PostgreSQL 支持 |
| `db-mysql` | MySQL 支持 |
| `db-sqlite` | SQLite 支持 |
| `cache-memory` | 内存缓存 |
| `cache-redis` | Redis 缓存 |
| `storage-local` | 本地文件存储 |
| `storage-s3` | S3 存储 |
| `workers-memory` | 内存任务队列 |
| `auth` | 认证支持 |
| `oauth2` | OAuth2 支持 |
| `mailer` | 邮件支持 |
| `scheduler` | 定时任务 |
| `oapi` | OpenAPI 文档 |

## 快速开始

### 最小示例

```rust
use tenon::prelude::*;

#[handler]
async fn hello() -> &'static str {
    "Hello, World!"
}

#[tokio::main]
async fn main() {
    tenon::init();
    
    let router = Router::new().get(hello);
    let acceptor = TcpListener::new("127.0.0.1:3000").bind().await;
    Server::new(acceptor).serve(router).await;
}
```

### 完整应用

```rust
use tenon::prelude::*;
use tenon::config::load_config;

#[tokio::main]
async fn main() -> tenon::Result<()> {
    // 初始化框架
    tenon::init();
    
    // 加载配置
    let config = load_config()?;
    
    // 创建路由
    let router = Router::new()
        .push(Router::with_path("api")
            .push(Router::with_path("users")
                .get(list_users)
                .post(create_user)));
    
    // 启动服务器
    let addr = format!("{}:{}", config.server.host, config.server.port);
    println!("Server running at http://{}", addr);
    
    let acceptor = TcpListener::new(&addr).bind().await;
    Server::new(acceptor).serve(router).await;
    
    Ok(())
}

#[handler]
async fn list_users() -> Json<Vec<User>> {
    Json(vec![
        User { id: 1, name: "Alice".to_string() },
        User { id: 2, name: "Bob".to_string() },
    ])
}

#[handler]
async fn create_user(req: &mut Request) -> Result<Json<User>> {
    let input: CreateUserInput = req.parse_json().await?;
    
    let user = User {
        id: 1,
        name: input.name,
    };
    
    Ok(Json(user))
}
```

## 模块概览

### tenon::config

配置管理：

```rust
use tenon::config::{load_config, SettingsExt};

let config = load_config()?;
let port = config.get::<u16>("server.port").unwrap_or(3000);
```

### tenon::db

数据库操作：

```rust
use tenon::db::{DbAppContext, Migrator};

let ctx = DbAppContext::new(config).await?;
let users = User::find().all(ctx.db()).await?;
```

### tenon::cache

缓存操作：

```rust
use tenon::cache::{create_cache, CacheBackend};

let cache = create_cache(&config.cache).await?;
cache.set("key", value.to_vec(), None).await?;
```

### tenon::auth

认证：

```rust
use tenon::auth::{JwtAuth, UserClaims, PasswordHasher};

let auth = JwtAuth::new(secret, 900, 604800);
let token = auth.generate_access_token(&claims)?;
```

### tenon::storage

文件存储：

```rust
use tenon::storage::{create_storage, StorageBackend};

let storage = create_storage(&config.storage).await?;
storage.put("path/to/file", bytes).await?;
```

## CLI 工具

Tenon 提供命令行工具：

```bash
# 创建新项目
tenon new my_app

# 数据库操作
tenon db migrate
tenon db rollback
tenon db status

# 代码生成
tenon generate model User name:string email:string
tenon generate controller Users

# 启动服务器
tenon start

# 启动 Worker
tenon worker
```

## 目录结构

```
my_app/
├── Cargo.toml
├── config/
│   ├── base.yaml
│   ├── development.yaml
│   └── production.yaml
├── migrations/
│   └── 20240115_create_users.sql
├── src/
│   ├── main.rs
│   ├── controllers/
│   │   └── mod.rs
│   ├── models/
│   │   └── mod.rs
│   ├── services/
│   │   └── mod.rs
│   └── workers/
│       └── mod.rs
└── tests/
    └── integration_test.rs
```

## 文档

- [完整文档](https://docs.rs/tenon)
- [示例项目](./examples)
- [API 参考](https://docs.rs/tenon)

## 许可证

MIT License
