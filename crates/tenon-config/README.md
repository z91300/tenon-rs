# tenon-config

Tenon 框架的配置管理模块，支持分层配置加载和验证。

## 功能

- **分层配置**: 按优先级加载 `base.yaml` < `{env}.yaml` < 环境变量
- **点号访问**: 使用 `config.get("database.url")` 访问嵌套配置
- **配置验证**: 自动验证配置值的有效性
- **类型安全**: 强类型的配置结构

## 使用方法

### 加载配置

```rust
use tenon_config::load_config;

// 自动从 config/ 目录加载配置
let config = load_config()?;

// 访问配置值
println!("Server port: {}", config.server.port);
println!("Database URL: {}", config.database.url);
```

### 点号访问

```rust
use tenon_config::{load_config, SettingsExt};

let config = load_config()?;

// 使用点号路径获取值
let port: Option<u16> = config.get("server.port");
let db_url: Option<String> = config.get("database.url");

// 获取字符串值
let host = config.get_string("server.host")?;

// 获取整数值
let max_connections = config.get_i64("database.max_connections")?;
```

### 配置文件结构

```yaml
# config/base.yaml - 基础配置
server:
  host: "0.0.0.0"
  port: 3000

database:
  url: "postgres://localhost/myapp"
  max_connections: 10
  min_connections: 1
  connect_timeout_sec: 30
  idle_timeout_sec: 600

logger:
  level: "info"
  format: "pretty"

cache:
  backend: "memory"
  ttl_sec: 3600

# config/development.yaml - 开发环境覆盖
server:
  port: 8080

logger:
  level: "debug"

# config/production.yaml - 生产环境覆盖
logger:
  level: "warn"
  format: "json"
```

### 环境变量覆盖

环境变量使用 `TENON_` 前缀和双下划线分隔：

```bash
# 覆盖 server.port
export TENON_SERVER__PORT=9000

# 覆盖 database.url
export TENON_DATABASE__URL="postgres://user:pass@host/db"

# 覆盖 logger.level
export TENON_LOGGER__LEVEL="debug"
```

### 配置验证

配置加载时会自动验证：

```rust
use tenon_config::validation::ConfigValidator;

// 验证配置
ConfigValidator::validate(&config)?;
```

验证内容包括：
- 端口范围 (1-65535)
- 数据库连接数 (min <= max)
- JWT 密钥长度 (>= 32 字符)
- 存储路径存在性
- 邮件配置完整性

## 配置结构

### ServerConfig

| 字段 | 类型 | 默认值 | 描述 |
|-----|------|-------|------|
| `environment` | String | "development" | 运行环境 |
| `host` | String | "0.0.0.0" | 监听地址 |
| `port` | u16 | 3000 | 监听端口 |

### DatabaseConfig

| 字段 | 类型 | 默认值 | 描述 |
|-----|------|-------|------|
| `url` | String | - | 数据库连接 URL |
| `max_connections` | u32 | 10 | 最大连接数 |
| `min_connections` | u32 | 1 | 最小连接数 |
| `connect_timeout_sec` | u64 | 30 | 连接超时(秒) |
| `idle_timeout_sec` | u64 | 600 | 空闲超时(秒) |

### CacheConfig

| 字段 | 类型 | 默认值 | 描述 |
|-----|------|-------|------|
| `backend` | String | "memory" | 后端类型 (memory/redis) |
| `url` | Option<String> | None | Redis URL |
| `ttl_sec` | u64 | 3600 | 默认 TTL(秒) |

### AuthConfig

| 字段 | 类型 | 默认值 | 描述 |
|-----|------|-------|------|
| `jwt.secret` | String | - | JWT 签名密钥 |
| `jwt.access_token_expiry_sec` | u64 | 900 | Access Token 过期时间 |
| `jwt.refresh_token_expiry_sec` | u64 | 604800 | Refresh Token 过期时间 |

## 示例

完整示例请参考 `examples/` 目录。
