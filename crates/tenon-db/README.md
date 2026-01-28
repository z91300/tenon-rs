# tenon-db

Tenon 框架的数据库模块，基于 SeaORM 提供数据库连接和迁移支持。

## 功能

- **连接池管理**: 基于 SeaORM 的数据库连接池
- **多数据库支持**: PostgreSQL、MySQL、SQLite
- **迁移系统**: 基于文件的数据库迁移
- **健康检查**: 数据库连接健康检查

## Feature Flags

```toml
[dependencies]
tenon-db = { version = "0.1", features = ["postgres"] }
```

| Feature | 描述 |
|---------|------|
| `postgres` | PostgreSQL 支持 |
| `mysql` | MySQL 支持 |
| `sqlite` | SQLite 支持 |

## 使用方法

### 创建数据库上下文

```rust
use tenon_db::DbAppContext;
use tenon_config::load_config;

#[tokio::main]
async fn main() -> Result<()> {
    let config = load_config()?;
    let ctx = DbAppContext::new(config).await?;
    
    // 使用数据库连接
    let db = ctx.db();
    
    Ok(())
}
```

### 数据库迁移

```rust
use tenon_db::Migrator;
use std::path::Path;

// 从目录加载迁移
let migrator = Migrator::load_from_dir(Path::new("migrations"))?;

// 运行迁移
let applied = migrator.migrate(db).await?;
println!("Applied {} migrations", applied.len());

// 回滚最后一个迁移
let rolled_back = migrator.rollback(db).await?;

// 查看迁移状态
let status = migrator.status(db).await?;
for (version, name, applied) in status {
    println!("{} - {} [{}]", version, name, if applied { "applied" } else { "pending" });
}
```

### 创建迁移文件

```rust
use tenon_db::generate_migration;
use std::path::Path;

// 生成迁移文件
let filename = generate_migration(Path::new("migrations"), "create_users_table")?;
// 生成文件: migrations/20240115120000_create_users_table.sql
```

### 迁移文件格式

```sql
-- migrations/20240115120000_create_users_table.sql

-- migrate:up
CREATE TABLE users (
    id SERIAL PRIMARY KEY,
    email VARCHAR(255) NOT NULL UNIQUE,
    password_hash VARCHAR(255) NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_users_email ON users(email);

-- migrate:down
DROP TABLE IF EXISTS users;
```

### 使用 SeaORM 实体

```rust
use sea_orm::{EntityTrait, ActiveModelTrait, Set};
use tenon_db::DbAppContext;

// 查询
let users = User::find().all(ctx.db()).await?;

// 插入
let user = user::ActiveModel {
    email: Set("user@example.com".to_string()),
    password_hash: Set(hash),
    ..Default::default()
};
let result = user.insert(ctx.db()).await?;

// 更新
let mut user: user::ActiveModel = User::find_by_id(1)
    .one(ctx.db())
    .await?
    .unwrap()
    .into();
user.email = Set("new@example.com".to_string());
user.update(ctx.db()).await?;

// 删除
User::delete_by_id(1).exec(ctx.db()).await?;
```

### 健康检查

```rust
use tenon_db::DatabasePool;

let pool = DatabasePool::connect(&config.database).await?;

// 检查数据库连接
if pool.health_check().await? {
    println!("Database is healthy");
}
```

## 配置

```yaml
# config/base.yaml
database:
  url: "postgres://user:password@localhost:5432/myapp"
  max_connections: 10
  min_connections: 1
  connect_timeout_sec: 30
  idle_timeout_sec: 600
```

## CLI 命令

```bash
# 运行迁移
tenon db migrate

# 回滚迁移
tenon db rollback

# 查看状态
tenon db status

# 创建迁移文件
tenon db create-migration add_posts_table

# 生成实体
tenon db entity -o src/models/_entities
```
