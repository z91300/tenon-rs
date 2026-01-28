# Tenon CLI

Tenon 框架的命令行工具，提供项目创建、代码生成、数据库操作等功能。

## 安装

```bash
cargo install --path cli
```

## 使用方法

### 查看帮助

```bash
tenon --help
```

### 创建新项目

```bash
tenon new myapp
```

### 启动开发服务器

```bash
tenon start
# 指定端口
tenon start --port 8080
```

### 生成代码

#### 生成控制器

```bash
tenon generate --type controller UserController
```

#### 生成模型

```bash
tenon generate --type model User name:string email:string age:integer
```

#### 生成任务

```bash
tenon generate --type task SendEmails
```

#### 生成 Worker

```bash
tenon generate --type worker EmailWorker
```

#### 生成 Mailer

```bash
tenon generate --type mailer WelcomeMailer
```

#### 生成完整 CRUD（Scaffold）

```bash
tenon generate --type scaffold Post title:string content:text
```

### 数据库操作

```bash
# 创建数据库
tenon db create

# 运行迁移
tenon db migrate

# 回滚最后一个迁移
tenon db down

# 重置数据库（删除、创建、迁移）
tenon db reset

# 填充示例数据
tenon db seed

# 删除数据库
tenon db drop
```

### 运行任务

```bash
tenon task send_emails
tenon task send_emails arg1 arg2
```

### 查看路由

```bash
tenon routes
```

### 生成文档

```bash
tenon docs
```

## 开发

### 构建

```bash
cargo build --release
```

### 运行

```bash
cargo run -- --help
```

### 测试

```bash
cargo test
```

## 命令列表

| 命令 | 说明 |
|------|------|
| `new` | 创建新项目 |
| `start` | 启动开发服务器 |
| `generate` | 生成代码（controller, model, task, worker, mailer, scaffold） |
| `db` | 数据库操作 |
| `task` | 运行任务 |
| `routes` | 列出所有路由 |
| `docs` | 生成文档 |

## 项目结构

```
cli/
├── src/
│   ├── main.rs              # CLI 入口
│   ├── commands/            # CLI 命令实现
│   ├── generators/          # 代码生成器
│   └── templates/           # 项目模板
├── Cargo.toml
└── README.md
```

## 依赖项

- `clap` - 命令行参数解析
- `anyhow` - 错误处理
- `tokio` - 异步运行时
- `colored` - 彩色输出

## 许可证

MIT OR Apache-2.0