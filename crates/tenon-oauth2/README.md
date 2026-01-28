# tenon-oauth2

Tenon 框架的 OAuth2 客户端模块，支持多种 OAuth2 提供商。

## 功能

- **OAuth2 授权流程**: 支持授权码流程
- **PKCE 支持**: 增强安全性
- **多提供商**: GitHub、Google 等
- **用户信息获取**: 自动解析用户信息

## 支持的提供商

| 提供商 | 模块 |
|-------|------|
| GitHub | `providers::GitHub` |
| Google | `providers::Google` |

## 使用方法

### 创建 OAuth2 客户端

```rust
use tenon_oauth2::{OAuth2Client, OAuth2Config};

let config = OAuth2Config {
    client_id: "your_client_id".to_string(),
    client_secret: "your_client_secret".to_string(),
    auth_url: "https://github.com/login/oauth/authorize".to_string(),
    token_url: "https://github.com/login/oauth/access_token".to_string(),
    redirect_url: "http://localhost:3000/auth/callback".to_string(),
    scopes: vec!["user:email".to_string()],
};

let client = OAuth2Client::new(config)?;
```

### 使用提供商

```rust
use tenon_oauth2::{OAuth2Client, providers::GitHub};

// 使用 GitHub 提供商
let client = OAuth2Client::from_provider::<GitHub>(
    "your_client_id".to_string(),
    "your_client_secret".to_string(),
    "http://localhost:3000/auth/github/callback".to_string(),
)?;
```

### 授权流程

```rust
use tenon_oauth2::OAuth2Client;

// 1. 生成授权 URL (带 PKCE)
let (auth_url, csrf_token, pkce_verifier) = client.authorize_url();

// 存储 csrf_token 和 pkce_verifier 到 session
session.insert("oauth_csrf", csrf_token.secret());
session.insert("oauth_pkce", pkce_verifier);

// 2. 重定向用户到 auth_url

// 3. 用户授权后，处理回调
let code = query.get("code")?;
let state = query.get("state")?;

// 验证 CSRF token
if state != session.get("oauth_csrf")? {
    return Err(AppError::auth("Invalid state"));
}

// 4. 交换授权码获取 Token
let pkce_verifier = session.get("oauth_pkce")?;
let tokens = client.exchange_code(code, pkce_verifier).await?;

println!("Access Token: {}", tokens.access_token);
```

### 获取用户信息

```rust
use tenon_oauth2::providers::GitHub;

// 获取用户信息
let user_info = client.fetch_user_info::<GitHub>(&tokens.access_token).await?;

println!("User ID: {}", user_info.id);
println!("Email: {:?}", user_info.email);
println!("Name: {:?}", user_info.name);
```

### 完整的登录处理

```rust
use salvo::prelude::*;
use tenon_oauth2::{OAuth2Client, providers::GitHub};

// 发起登录
#[handler]
async fn github_login(res: &mut Response, depot: &mut Depot) {
    let client = depot.get::<OAuth2Client>("github_oauth")?;
    
    let (auth_url, csrf_token, pkce_verifier) = client.authorize_url();
    
    // 存储到 session
    let session = depot.session_mut()?;
    session.insert("oauth_csrf", csrf_token.secret())?;
    session.insert("oauth_pkce", serde_json::to_string(&pkce_verifier)?)?;
    
    res.render(Redirect::found(auth_url));
}

// 处理回调
#[handler]
async fn github_callback(
    req: &mut Request,
    res: &mut Response,
    depot: &mut Depot,
) -> Result<Json<LoginResponse>> {
    let client = depot.get::<OAuth2Client>("github_oauth")?;
    let session = depot.session_mut()?;
    
    let code = req.query::<String>("code")?;
    let state = req.query::<String>("state")?;
    
    // 验证 state
    let saved_state: String = session.get("oauth_csrf")?;
    if state != saved_state {
        return Err(AppError::auth("Invalid OAuth state"));
    }
    
    // 获取 PKCE verifier
    let pkce_json: String = session.get("oauth_pkce")?;
    let pkce_verifier = serde_json::from_str(&pkce_json)?;
    
    // 交换 token
    let tokens = client.exchange_code(&code, pkce_verifier).await?;
    
    // 获取用户信息
    let user_info = client.fetch_user_info::<GitHub>(&tokens.access_token).await?;
    
    // 创建或更新用户
    let user = find_or_create_user(&user_info).await?;
    
    // 生成应用 JWT
    let jwt = generate_jwt(&user)?;
    
    Ok(Json(LoginResponse {
        token: jwt,
        user: user.into(),
    }))
}
```

## 配置提供商

### GitHub

1. 访问 https://github.com/settings/developers
2. 创建 OAuth App
3. 设置回调 URL: `http://localhost:3000/auth/github/callback`

```yaml
# config/base.yaml (不要提交到版本控制)
oauth:
  github:
    client_id: "your_github_client_id"
    client_secret: "your_github_client_secret"
```

### Google

1. 访问 https://console.cloud.google.com/apis/credentials
2. 创建 OAuth 2.0 客户端
3. 设置回调 URL: `http://localhost:3000/auth/google/callback`

```yaml
oauth:
  google:
    client_id: "your_google_client_id"
    client_secret: "your_google_client_secret"
```

## 自定义提供商

```rust
use tenon_oauth2::providers::OAuthProvider;
use tenon_oauth2::OAuth2UserInfo;

pub struct MyProvider;

impl OAuthProvider for MyProvider {
    fn name() -> &'static str {
        "my_provider"
    }
    
    fn auth_url() -> &'static str {
        "https://provider.com/oauth/authorize"
    }
    
    fn token_url() -> &'static str {
        "https://provider.com/oauth/token"
    }
    
    fn user_info_url() -> &'static str {
        "https://provider.com/api/user"
    }
    
    fn default_scopes() -> Vec<&'static str> {
        vec!["profile", "email"]
    }
    
    fn parse_user_info(json: serde_json::Value) -> Result<OAuth2UserInfo> {
        Ok(OAuth2UserInfo {
            id: json["id"].as_str().unwrap_or_default().to_string(),
            email: json["email"].as_str().map(String::from),
            name: json["name"].as_str().map(String::from),
            avatar_url: json["avatar"].as_str().map(String::from),
            provider: Self::name().to_string(),
            extra: json,
        })
    }
}
```

## 安全注意事项

1. **始终使用 PKCE**: 防止授权码拦截攻击
2. **验证 State**: 防止 CSRF 攻击
3. **HTTPS**: 生产环境必须使用 HTTPS
4. **Secret 保护**: 不要将 client_secret 提交到版本控制
