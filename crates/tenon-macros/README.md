# tenon-macros

Tenon 框架的过程宏模块，提供代码生成宏。

## 功能

- **Worker 派生宏**: 自动生成 Worker 实现
- **Task 派生宏**: 自动生成定时任务实现

## 计划中的宏

### #[derive(Worker)]

```rust
use tenon_macros::Worker;
use serde::{Serialize, Deserialize};

#[derive(Worker)]
#[worker(name = "send_email", queue = "mailers", max_attempts = 3)]
pub struct SendEmailWorker;

#[derive(Serialize, Deserialize)]
pub struct SendEmailArgs {
    pub to: String,
    pub subject: String,
    pub body: String,
}

impl SendEmailWorker {
    async fn perform(ctx: WorkerContext, args: SendEmailArgs) -> Result<()> {
        // 发送邮件逻辑
        Ok(())
    }
}
```

### #[derive(Task)]

```rust
use tenon_macros::Task;

#[derive(Task)]
#[task(name = "cleanup", schedule = "0 0 * * *")]
pub struct CleanupTask;

impl CleanupTask {
    async fn run(&self) -> Result<()> {
        // 清理逻辑
        Ok(())
    }
}
```

### #[handler]

```rust
use tenon_macros::handler;

#[handler]
async fn index(req: &mut Request) -> Json<Response> {
    Json(Response { message: "Hello" })
}
```

## 当前状态

此模块目前是占位符，过程宏正在开发中。

## 开发计划

1. `#[derive(Worker)]` - 简化 Worker 定义
2. `#[derive(Task)]` - 简化定时任务定义
3. `#[model]` - 数据模型辅助宏
4. `#[api]` - API 路由生成宏

## 贡献

欢迎为此模块贡献代码！请参考主项目的贡献指南。
