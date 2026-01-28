# tenon-workers

Tenon 框架的后台任务处理模块，支持异步任务队列和 Worker。

## 功能

- **异步任务队列**: 支持内存队列
- **任务优先级**: 高/中/低优先级
- **延迟执行**: 支持延迟任务
- **重试机制**: 指数退避重试
- **并发控制**: 可配置的 Worker 并发数

## Feature Flags

```toml
[dependencies]
tenon-workers = { version = "0.1", features = ["memory"] }
```

| Feature | 描述 |
|---------|------|
| `memory` | 内存队列 |

## 使用方法

### 定义 Worker

```rust
use tenon_workers::{Worker, WorkerContext};
use async_trait::async_trait;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct SendEmailArgs {
    pub to: String,
    pub subject: String,
    pub body: String,
}

pub struct SendEmailWorker;

#[async_trait]
impl Worker for SendEmailWorker {
    type Args = SendEmailArgs;
    
    fn name() -> &'static str {
        "send_email"
    }
    
    fn queue() -> &'static str {
        "default"
    }
    
    fn max_attempts() -> u32 {
        3
    }
    
    async fn perform(ctx: WorkerContext, args: Self::Args) -> tenon_core::error::Result<()> {
        // 发送邮件逻辑
        println!("Sending email to: {}", args.to);
        
        // 模拟发送
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        
        Ok(())
    }
}
```

### 入队任务

```rust
use tenon_workers::{enqueue, enqueue_in};
use std::time::Duration;

// 立即执行
let job = enqueue::<SendEmailWorker>(SendEmailArgs {
    to: "user@example.com".to_string(),
    subject: "Welcome".to_string(),
    body: "Hello!".to_string(),
})?;

// 延迟 5 分钟执行
let job = enqueue_in::<SendEmailWorker>(
    SendEmailArgs {
        to: "user@example.com".to_string(),
        subject: "Reminder".to_string(),
        body: "Don't forget!".to_string(),
    },
    Duration::from_secs(300),
)?;
```

### 启动 Worker Runner

```rust
use tenon_workers::{WorkerRunner, WorkerRegistry, MemoryQueue, RunnerConfig};
use std::sync::Arc;

// 创建队列
let queue = Arc::new(MemoryQueue::new());

// 创建注册表
let mut registry = WorkerRegistry::new();
registry.register::<SendEmailWorker>();

// 配置 Runner
let config = RunnerConfig {
    concurrency: 4,
    poll_interval_ms: 100,
    queues: vec!["default".to_string()],
};

// 创建并启动 Runner
let runner = WorkerRunner::new(queue, Arc::new(registry), config);
runner.run().await?;
```

### 任务优先级

```rust
use tenon_workers::{Job, JobStatus};

// 高优先级任务
let mut job = Job::new("urgent_task", r#"{"data": "important"}"#.to_string());
job.priority = 10; // 数字越大优先级越高

// 低优先级任务
let mut job = Job::new("background_task", r#"{"data": "normal"}"#.to_string());
job.priority = 1;
```

### 获取任务状态

```rust
// 获取任务
let job = queue.get(&job_id).await?;

if let Some(job) = job {
    match job.status {
        JobStatus::Pending => println!("Task is pending"),
        JobStatus::Running => println!("Task is running"),
        JobStatus::Completed => println!("Task completed"),
        JobStatus::Failed => println!("Task failed: {:?}", job.error),
    }
}
```

## Worker 示例

### 图片处理 Worker

```rust
#[derive(Serialize, Deserialize)]
pub struct ProcessImageArgs {
    pub image_path: String,
    pub sizes: Vec<(u32, u32)>,
}

pub struct ProcessImageWorker;

#[async_trait]
impl Worker for ProcessImageWorker {
    type Args = ProcessImageArgs;
    
    fn name() -> &'static str { "process_image" }
    fn queue() -> &'static str { "images" }
    fn max_attempts() -> u32 { 2 }
    
    async fn perform(_ctx: WorkerContext, args: Self::Args) -> Result<()> {
        for (width, height) in args.sizes {
            // 处理图片
            resize_image(&args.image_path, width, height).await?;
        }
        Ok(())
    }
}
```

### 数据同步 Worker

```rust
#[derive(Serialize, Deserialize)]
pub struct SyncDataArgs {
    pub user_id: i64,
    pub source: String,
}

pub struct SyncDataWorker;

#[async_trait]
impl Worker for SyncDataWorker {
    type Args = SyncDataArgs;
    
    fn name() -> &'static str { "sync_data" }
    fn queue() -> &'static str { "sync" }
    fn max_attempts() -> u32 { 5 }
    
    // 自定义重试延迟
    fn retry_delay(attempt: u32) -> std::time::Duration {
        // 指数退避: 1s, 2s, 4s, 8s, 16s...
        std::time::Duration::from_secs(2u64.pow(attempt - 1))
    }
    
    async fn perform(_ctx: WorkerContext, args: Self::Args) -> Result<()> {
        sync_user_data(args.user_id, &args.source).await
    }
}
```

## 配置

```yaml
# config/base.yaml
queue:
  backend: "memory"
  
workers:
  mode: "async"
  concurrency: 4
  poll_interval_ms: 100
  queues:
    - default
    - images
    - sync
```

## 与 Salvo 集成

```rust
use salvo::prelude::*;
use tenon_workers::{MemoryQueue, enqueue};
use std::sync::Arc;

#[handler]
async fn create_order(req: &mut Request, depot: &Depot) -> Result<Json<Order>> {
    // 创建订单
    let order = create_order_in_db(req).await?;
    
    // 入队后台任务
    enqueue::<SendOrderConfirmationWorker>(SendOrderConfirmationArgs {
        order_id: order.id,
        email: order.customer_email.clone(),
    })?;
    
    Ok(Json(order))
}
```

## 最佳实践

1. **幂等性**: Worker 应该是幂等的，支持安全重试
2. **超时**: 长时间运行的任务应设置超时
3. **监控**: 监控队列长度和任务失败率
4. **日志**: 记录任务执行详情
5. **错误处理**: 正确处理和报告错误
