# tenon-auth

Tenon 框架的认证模块，提供 JWT 认证和密码哈希功能。

## 功能

- **JWT 认证**: Access Token 和 Refresh Token
- **密码哈希**: 基于 Argon2 的安全密码哈希
- **中间件**: 认证中间件支持
- **角色授权**: 基于角色的访问控制

## Feature Flags

```toml
[dependencies]
tenon-auth = { version = "0.1", features = ["jwt", "password"] }
```

| Feature | 描述 |
|---------|------|
| `jwt` | JWT Token 支持 |
| `password` | 密码哈希支持 |

## 使用方法

### JWT 认证

```rust
use tenon_auth::{JwtAuth, UserClaims};

// 创建 JWT 认证器
let auth = JwtAuth::new(
    "your-secret-key-at-least-32-characters",
    900,    // access token 过期时间 (秒)
    604800, // refresh token 过期时间 (秒)
);

// 创建用户声明
let claims = UserClaims::new("user-123")
    .with_email("user@example.com")
    .with_roles(vec!["user".to_string(), "admin".to_string()]);

// 生成 Access Token
let access_token = auth.generate_access_token(&claims)?;

// 生成 Refresh Token
let refresh_token = auth.generate_refresh_token(&claims)?;

// 验证 Token
let verified_claims = auth.verify_token(&access_token)?;
println!("User ID: {}", verified_claims.sub);

// 刷新 Token
let new_access_token = auth.refresh_access_token(&refresh_token)?;
```

### 密码哈希

```rust
use tenon_auth::PasswordHasher;

let hasher = PasswordHasher::new();

// 哈希密码
let hash = hasher.hash("my_password")?;

// 验证密码
if hasher.verify("my_password", &hash)? {
    println!("Password is correct");
}
```

### 认证中间件

```rust
use tenon_auth::AuthMiddleware;
use salvo::prelude::*;

// 创建认证中间件
let auth_middleware = AuthMiddleware::new("your-secret-key");

// 应用到路由
let router = Router::new()
    .push(
        Router::with_path("api")
            .hoop(auth_middleware)
            .get(protected_handler)
    );

#[handler]
async fn protected_handler(depot: &Depot) -> &'static str {
    // 获取当前用户
    if let Some(claims) = depot.get::<UserClaims>("user") {
        println!("User: {}", claims.sub);
    }
    "Protected resource"
}
```

### 用户认证流程

```rust
use tenon_auth::{JwtAuth, PasswordHasher, UserClaims};

// 用户注册
async fn register(db: &DatabaseConnection, email: &str, password: &str) -> Result<User> {
    let hasher = PasswordHasher::new();
    let password_hash = hasher.hash(password)?;
    
    let user = user::ActiveModel {
        email: Set(email.to_string()),
        password_hash: Set(password_hash),
        ..Default::default()
    };
    
    Ok(user.insert(db).await?)
}

// 用户登录
async fn login(
    db: &DatabaseConnection,
    auth: &JwtAuth,
    email: &str,
    password: &str,
) -> Result<TokenResponse> {
    let hasher = PasswordHasher::new();
    
    // 查找用户
    let user = User::find()
        .filter(user::Column::Email.eq(email))
        .one(db)
        .await?
        .ok_or(AppError::auth("Invalid credentials"))?;
    
    // 验证密码
    if !hasher.verify(password, &user.password_hash)? {
        return Err(AppError::auth("Invalid credentials"));
    }
    
    // 生成 Token
    let claims = UserClaims::new(&user.id.to_string())
        .with_email(&user.email);
    
    Ok(TokenResponse {
        access_token: auth.generate_access_token(&claims)?,
        refresh_token: auth.generate_refresh_token(&claims)?,
        expires_in: 900,
    })
}

// Token 刷新
async fn refresh(auth: &JwtAuth, refresh_token: &str) -> Result<TokenResponse> {
    let access_token = auth.refresh_access_token(refresh_token)?;
    
    Ok(TokenResponse {
        access_token,
        refresh_token: refresh_token.to_string(),
        expires_in: 900,
    })
}
```

### 角色授权

```rust
use tenon_auth::UserClaims;

fn check_admin(claims: &UserClaims) -> bool {
    claims.roles.contains(&"admin".to_string())
}

#[handler]
async fn admin_only(depot: &Depot) -> Result<&'static str> {
    let claims = depot.get::<UserClaims>("user")
        .ok_or(AppError::auth("Not authenticated"))?;
    
    if !check_admin(claims) {
        return Err(AppError::auth("Admin access required"));
    }
    
    Ok("Admin resource")
}
```

## 配置

```yaml
# config/base.yaml
auth:
  jwt:
    secret: "your-super-secret-key-at-least-32-characters-long"
    access_token_expiry_sec: 900      # 15 分钟
    refresh_token_expiry_sec: 604800  # 7 天
    issuer: "tenon-app"
  session:
    secret: "session-secret-key"
    expiry_sec: 86400
```

## 安全最佳实践

1. **JWT Secret**: 使用至少 32 字符的强随机密钥
2. **Token 过期**: Access Token 应短期有效 (15-60 分钟)
3. **Refresh Token**: 长期有效但应安全存储
4. **密码策略**: 强制使用强密码
5. **HTTPS**: 生产环境必须使用 HTTPS
6. **Token 存储**: 客户端应安全存储 Token
