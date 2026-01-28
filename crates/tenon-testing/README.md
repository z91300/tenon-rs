# tenon-testing

Tenon 框架的测试工具模块，提供便捷的测试辅助函数和断言宏。

## 功能

- **TestServer**: HTTP 测试服务器
- **TestDb**: 测试数据库辅助
- **断言宏**: 便捷的断言工具

## 使用方法

### TestServer

```rust
use tenon_testing::TestServer;
use salvo::prelude::*;

#[tokio::test]
async fn test_api() {
    // 创建路由
    let router = Router::new()
        .get(index)
        .push(Router::with_path("users").get(list_users));
    
    // 创建测试服务器
    let server = TestServer::new(router);
    
    // 发送请求并断言
    let response = server.get("/").await;
    response.assert_success();
}
```

### TestResponse

```rust
use tenon_testing::{TestServer, TestResponse};

#[tokio::test]
async fn test_json_response() {
    let server = TestServer::new(router);
    
    let response = server.get("/api/users").await;
    
    // 断言状态码
    response.assert_status(StatusCode::OK);
    
    // 获取 JSON
    let users: Vec<User> = response.json().unwrap();
    assert_eq!(users.len(), 2);
    
    // 断言 header
    assert_eq!(response.header("content-type"), Some("application/json"));
}
```

### 断言宏

```rust
use tenon_testing::{assert_status, assert_success, assert_json_field};

#[tokio::test]
async fn test_with_macros() {
    let response = server.get("/api/user/1").await;
    
    // 断言状态码
    assert_status!(response, StatusCode::OK);
    
    // 断言成功
    assert_success!(response);
    
    // 断言 JSON 字段
    let json: serde_json::Value = response.json().unwrap();
    assert_json_field!(json, "id", 1);
    assert_json_field!(json, "name", "Alice");
}
```

### TestDb

```rust
use tenon_testing::TestDb;

#[tokio::test]
async fn test_with_db() {
    // 创建测试数据库
    let db = TestDb::new().await.unwrap();
    
    // 运行迁移
    db.migrate().await.unwrap();
    
    // 使用数据库连接
    let user = User::find_by_id(1)
        .one(db.connection())
        .await
        .unwrap();
    
    assert!(user.is_some());
}
```

## 完整测试示例

### API 测试

```rust
use tenon_testing::{TestServer, TestResponse};
use salvo::prelude::*;
use serde_json::json;

fn create_router() -> Router {
    Router::new()
        .push(Router::with_path("api/users")
            .get(list_users)
            .post(create_user))
        .push(Router::with_path("api/users/<id>")
            .get(get_user)
            .put(update_user)
            .delete(delete_user))
}

#[tokio::test]
async fn test_list_users() {
    let server = TestServer::new(create_router());
    
    let response = server.get("/api/users").await;
    response.assert_success();
    
    let users: Vec<User> = response.json().unwrap();
    assert!(!users.is_empty());
}

#[tokio::test]
async fn test_create_user() {
    let server = TestServer::new(create_router());
    
    let response = server
        .post("/api/users")
        .json(&json!({
            "name": "Alice",
            "email": "alice@example.com"
        }))
        .await;
    
    response.assert_status(StatusCode::CREATED);
    
    let user: User = response.json().unwrap();
    assert_eq!(user.name, "Alice");
}

#[tokio::test]
async fn test_get_user_not_found() {
    let server = TestServer::new(create_router());
    
    let response = server.get("/api/users/999").await;
    response.assert_not_found();
}

#[tokio::test]
async fn test_unauthorized_access() {
    let server = TestServer::new(create_router());
    
    // 没有认证 header
    let response = server.get("/api/admin").await;
    response.assert_unauthorized();
}
```

### 数据库集成测试

```rust
use tenon_testing::TestDb;
use tenon_db::DbAppContext;

#[tokio::test]
async fn test_user_creation() {
    let db = TestDb::new().await.unwrap();
    
    // 创建用户
    let user = user::ActiveModel {
        name: Set("Test User".to_string()),
        email: Set("test@example.com".to_string()),
        ..Default::default()
    };
    
    let result = user.insert(db.connection()).await.unwrap();
    
    // 验证创建
    assert!(result.id > 0);
    
    // 查询验证
    let found = User::find_by_id(result.id)
        .one(db.connection())
        .await
        .unwrap();
    
    assert!(found.is_some());
    assert_eq!(found.unwrap().name, "Test User");
}
```

### 认证测试

```rust
use tenon_testing::TestServer;
use tenon_auth::JwtAuth;

#[tokio::test]
async fn test_authenticated_endpoint() {
    let server = TestServer::new(create_authenticated_router());
    let auth = JwtAuth::new("test-secret-key-32-characters-long", 900, 604800);
    
    // 生成测试 token
    let claims = UserClaims::new("user-1").with_roles(vec!["user".to_string()]);
    let token = auth.generate_access_token(&claims).unwrap();
    
    // 带认证请求
    let response = server
        .get("/api/profile")
        .header("Authorization", &format!("Bearer {}", token))
        .await;
    
    response.assert_success();
}
```

## 配置

```yaml
# config/test.yaml
database:
  url: "sqlite::memory:"
  
logger:
  level: "warn"  # 减少测试输出
```

## 最佳实践

1. **隔离测试**: 每个测试使用独立的数据库
2. **清理数据**: 测试后清理创建的数据
3. **模拟依赖**: 使用 mock 替代外部服务
4. **并行安全**: 确保测试可以并行运行
5. **快速反馈**: 保持测试快速执行
