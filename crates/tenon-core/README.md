# tenon-core

Tenon 框架的核心抽象层，提供基础类型定义、错误处理和 trait 定义。

## 功能

- **AppContext**: 应用上下文，用于存储共享资源
- **Error Handling**: 统一的错误处理类型 `AppError` 和 `Result`
- **Traits**: 可插拔后端的 trait 定义（Cache、Storage、Queue、Mailer）
- **Routing Macros**: 路由定义宏

## 使用方法

### 错误处理

```rust
use tenon_core::error::{AppError, Result};

fn my_function() -> Result<String> {
    // 返回配置错误
    Err(AppError::config("Invalid configuration"))
}

fn handle_auth() -> Result<()> {
    // 返回认证错误
    Err(AppError::auth("Token expired"))
}
```

### AppContext

```rust
use tenon_core::app::AppContext;

// 创建应用上下文
let ctx = AppContext::new()?;

// 存储共享资源
ctx.store().insert(my_service);

// 获取共享资源
let service = ctx.store().get::<MyService>()?;
```

### 路由宏

```rust
use tenon_core::{controller, routes};

// 定义控制器
controller!(UsersController);

// 定义路由
routes!(api_routes,
    get "/" => index,
    post "/" => create,
    get "/:id" => show,
);
```

### 实现自定义后端

```rust
use tenon_core::traits::CacheBackend;
use async_trait::async_trait;

#[async_trait]
impl CacheBackend for MyCache {
    async fn get(&self, key: &str) -> Result<Option<Vec<u8>>> {
        // 实现获取逻辑
    }
    
    async fn set(&self, key: &str, value: Vec<u8>, ttl: Option<Duration>) -> Result<()> {
        // 实现设置逻辑
    }
    
    // ... 其他方法
}
```

## 可用的 Traits

| Trait | 描述 |
|-------|------|
| `CacheBackend` | 缓存后端接口 |
| `StorageBackend` | 文件存储后端接口 |
| `QueueBackend` | 队列后端接口 |
| `MailerBackend` | 邮件发送后端接口 |

## 错误类型

| 错误变体 | 描述 |
|---------|------|
| `AppError::Config` | 配置错误 |
| `AppError::Database` | 数据库错误 |
| `AppError::Validation` | 验证错误 |
| `AppError::NotFound` | 资源未找到 |
| `AppError::Auth` | 认证/授权错误 |
| `AppError::Storage` | 存储错误 |
| `AppError::Mailer` | 邮件发送错误 |
| `AppError::Internal` | 内部错误 |
