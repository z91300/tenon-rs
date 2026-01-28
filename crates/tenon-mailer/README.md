# tenon-mailer

Tenon 框架的邮件发送模块，支持 SMTP 和测试桩。

## 功能

- **SMTP 发送**: 支持 TLS/STARTTLS
- **测试桩**: 开发环境的邮件捕获
- **HTML 邮件**: 支持 HTML 和纯文本
- **抄送/密送**: 完整的邮件功能

## Feature Flags

```toml
[dependencies]
tenon-mailer = { version = "0.1", features = ["smtp"] }
```

| Feature | 描述 |
|---------|------|
| `smtp` | SMTP 邮件发送 |

## 使用方法

### 创建邮件发送器

```rust
use tenon_mailer::create_mailer;
use tenon_config::MailerConfig;

let config = MailerConfig {
    backend: "smtp".to_string(),
    default_from: "noreply@example.com".to_string(),
    smtp: Some(SmtpConfig {
        host: "smtp.example.com".to_string(),
        port: 587,
        secure: false,
        starttls: true,
        user: Some("user@example.com".to_string()),
        password: Some("password".to_string()),
    }),
};

let mailer = create_mailer(&config)?;
```

### 发送邮件

```rust
use tenon_core::traits::Email;

let email = Email {
    from: "sender@example.com".to_string(),
    to: vec!["recipient@example.com".to_string()],
    cc: vec![],
    bcc: vec![],
    reply_to: Some("reply@example.com".to_string()),
    subject: "Welcome to our app!".to_string(),
    text_body: Some("Welcome to our app!".to_string()),
    html_body: Some("<h1>Welcome!</h1><p>Thanks for signing up.</p>".to_string()),
    attachments: vec![],
};

mailer.send(email).await?;
```

### 使用 Builder 模式

```rust
use tenon_core::traits::Email;

let email = Email::builder()
    .from("sender@example.com")
    .to("recipient@example.com")
    .subject("Welcome!")
    .html("<h1>Welcome!</h1>")
    .text("Welcome!")
    .build();

mailer.send(email).await?;
```

### 测试邮件发送器

```rust
use tenon_mailer::StubMailer;

// 创建测试桩
let mailer = StubMailer::new();

// 发送邮件 (不会真正发送)
mailer.send(email).await?;

// 获取已发送的邮件
let deliveries = mailer.deliveries();
assert_eq!(deliveries.len(), 1);
assert_eq!(deliveries[0].to, vec!["recipient@example.com"]);

// 清空记录
mailer.clear();
```

## 邮件模板示例

### 欢迎邮件

```rust
async fn send_welcome_email(mailer: &impl MailerBackend, user: &User) -> Result<()> {
    let html = format!(r#"
        <html>
        <body>
            <h1>Welcome, {}!</h1>
            <p>Thanks for joining us. Your account has been created.</p>
            <p>Click <a href="https://example.com/verify?token={}">here</a> to verify your email.</p>
        </body>
        </html>
    "#, user.name, user.verification_token);
    
    let email = Email {
        from: "welcome@example.com".to_string(),
        to: vec![user.email.clone()],
        cc: vec![],
        bcc: vec![],
        reply_to: None,
        subject: format!("Welcome to Example, {}!", user.name),
        text_body: Some(format!("Welcome, {}! Please verify your email.", user.name)),
        html_body: Some(html),
        attachments: vec![],
    };
    
    mailer.send(email).await
}
```

### 密码重置邮件

```rust
async fn send_password_reset(
    mailer: &impl MailerBackend,
    email: &str,
    reset_token: &str,
) -> Result<()> {
    let reset_url = format!("https://example.com/reset-password?token={}", reset_token);
    
    let email = Email {
        from: "security@example.com".to_string(),
        to: vec![email.to_string()],
        cc: vec![],
        bcc: vec![],
        reply_to: None,
        subject: "Password Reset Request".to_string(),
        text_body: Some(format!(
            "Click this link to reset your password: {}\n\nThis link expires in 1 hour.",
            reset_url
        )),
        html_body: Some(format!(r#"
            <h2>Password Reset</h2>
            <p>Click the button below to reset your password:</p>
            <p><a href="{}" style="padding: 10px 20px; background: #007bff; color: white; text-decoration: none; border-radius: 5px;">Reset Password</a></p>
            <p>This link expires in 1 hour.</p>
        "#, reset_url)),
        attachments: vec![],
    };
    
    mailer.send(email).await
}
```

## 配置

### SMTP 配置

```yaml
# config/base.yaml
mailer:
  backend: "smtp"
  default_from: "noreply@example.com"
  smtp:
    host: "smtp.example.com"
    port: 587
    secure: false      # 使用隐式 TLS (端口 465)
    starttls: true     # 使用 STARTTLS (端口 587)
    user: "smtp_user"
    password: "smtp_password"
```

### 开发环境

```yaml
# config/development.yaml
mailer:
  backend: "stub"  # 不发送真实邮件
```

### 常见 SMTP 配置

#### Gmail

```yaml
smtp:
  host: "smtp.gmail.com"
  port: 587
  starttls: true
  user: "your-email@gmail.com"
  password: "app-specific-password"
```

#### SendGrid

```yaml
smtp:
  host: "smtp.sendgrid.net"
  port: 587
  starttls: true
  user: "apikey"
  password: "your-sendgrid-api-key"
```

#### Mailgun

```yaml
smtp:
  host: "smtp.mailgun.org"
  port: 587
  starttls: true
  user: "postmaster@your-domain.mailgun.org"
  password: "your-mailgun-password"
```

## 测试

```rust
#[tokio::test]
async fn test_email_sending() {
    let mailer = StubMailer::new();
    
    let email = Email {
        from: "test@example.com".to_string(),
        to: vec!["user@example.com".to_string()],
        subject: "Test".to_string(),
        text_body: Some("Test body".to_string()),
        ..Default::default()
    };
    
    mailer.send(email).await.unwrap();
    
    let deliveries = mailer.deliveries();
    assert_eq!(deliveries.len(), 1);
    assert_eq!(deliveries[0].subject, "Test");
}
```

## 安全注意事项

1. **使用 TLS**: 生产环境必须启用 TLS
2. **密码安全**: 使用环境变量存储 SMTP 密码
3. **发送限制**: 注意 SMTP 服务商的发送限制
4. **SPF/DKIM**: 配置 DNS 记录防止邮件被标记为垃圾邮件
