# tenon-cache

Tenon 框架的缓存模块，提供内存和 Redis 缓存后端。

## 功能

- **多后端支持**: 内存缓存 (Moka) 和 Redis
- **TTL 支持**: 全局和每键独立的过期时间
- **JSON 序列化**: 便捷的 JSON 存取方法
- **异步 API**: 完全异步的接口

## Feature Flags

```toml
[dependencies]
tenon-cache = { version = "0.1", features = ["memory", "redis"] }
```

| Feature | 描述 |
|---------|------|
| `memory` | 内存缓存 (基于 Moka) |
| `redis` | Redis 缓存 |

## 使用方法

### 创建缓存

```rust
use tenon_cache::create_cache;
use tenon_config::CacheConfig;

let config = CacheConfig {
    backend: "memory".to_string(),
    url: None,
    ttl_sec: 3600,
};

let cache = create_cache(&config).await?;
```

### 基本操作

```rust
use std::time::Duration;

// 设置值
cache.set("key", b"value".to_vec(), None).await?;

// 设置值并指定 TTL
cache.set("temp_key", b"temp".to_vec(), Some(Duration::from_secs(60))).await?;

// 获取值
if let Some(value) = cache.get("key").await? {
    println!("Value: {:?}", value);
}

// 检查键是否存在
if cache.exists("key").await? {
    println!("Key exists");
}

// 删除值
cache.delete("key").await?;

// 清空缓存
cache.clear().await?;
```

### JSON 操作

```rust
use tenon_core::traits::CacheBackendExt;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
struct User {
    id: i64,
    name: String,
}

// 存储 JSON
let user = User { id: 1, name: "Alice".to_string() };
cache.set_json("user:1", &user, None).await?;

// 获取 JSON
let user: Option<User> = cache.get_json("user:1").await?;
```

### 内存缓存

```rust
use tenon_cache::MemoryCache;

// 创建内存缓存，默认 TTL 3600 秒
let cache = MemoryCache::new(3600);

// 获取缓存统计
let stats = cache.stats();
println!("Entries: {}, Hits: {}, Misses: {}", 
    stats.entry_count, stats.hit_count, stats.miss_count);
```

### Redis 缓存

```rust
use tenon_cache::RedisCache;

// 连接 Redis
let cache = RedisCache::new("redis://127.0.0.1:6379/", 3600).await?;

// 健康检查
if cache.health_check().await? {
    println!("Redis is healthy");
}

// 获取统计信息
let stats = cache.stats().await?;
println!("Redis stats: {:?}", stats);
```

## 缓存模式示例

### 缓存穿透保护

```rust
async fn get_user(cache: &impl CacheBackend, db: &DatabaseConnection, id: i64) -> Result<Option<User>> {
    let key = format!("user:{}", id);
    
    // 先查缓存
    if let Some(bytes) = cache.get(&key).await? {
        return Ok(Some(serde_json::from_slice(&bytes)?));
    }
    
    // 缓存未命中，查数据库
    let user = User::find_by_id(id).one(db).await?;
    
    // 写入缓存
    if let Some(ref user) = user {
        let bytes = serde_json::to_vec(user)?;
        cache.set(&key, bytes, Some(Duration::from_secs(300))).await?;
    }
    
    Ok(user)
}
```

### 缓存失效

```rust
async fn update_user(cache: &impl CacheBackend, db: &DatabaseConnection, user: User) -> Result<()> {
    // 更新数据库
    user.update(db).await?;
    
    // 删除缓存
    cache.delete(&format!("user:{}", user.id)).await?;
    
    Ok(())
}
```

## 配置

```yaml
# config/base.yaml
cache:
  backend: "memory"  # 或 "redis"
  url: "redis://127.0.0.1:6379/"  # Redis URL (可选)
  ttl_sec: 3600  # 默认 TTL
```

## 注意事项

- 内存缓存在应用重启后会丢失数据
- Redis 缓存需要确保 Redis 服务可用
- 大对象建议压缩后再缓存
- 敏感数据不应直接缓存
