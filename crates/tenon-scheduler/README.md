# tenon-scheduler

Tenon 框架的任务调度模块，支持 Cron 表达式定时任务。

## 功能

- **Cron 调度**: 使用标准 Cron 表达式
- **时区支持**: 支持自定义时区
- **任务超时**: 可配置任务执行超时
- **优雅关闭**: 支持优雅停止调度器

## 使用方法

### 定义定时任务

```rust
use tenon_scheduler::Task;
use async_trait::async_trait;
use tenon_core::error::Result;

pub struct CleanupTask;

#[async_trait]
impl Task for CleanupTask {
    fn name(&self) -> &'static str {
        "cleanup"
    }
    
    fn schedule(&self) -> &'static str {
        "0 0 * * *"  // 每天午夜执行
    }
    
    async fn run(&self) -> Result<()> {
        // 清理逻辑
        println!("Running cleanup task...");
        cleanup_old_records().await?;
        Ok(())
    }
}
```

### 创建调度器

```rust
use tenon_scheduler::{Scheduler, ScheduledTask};

// 创建调度器
let mut scheduler = Scheduler::new();

// 添加任务
scheduler.add(ScheduledTask::new(
    Box::new(CleanupTask),
    "0 0 * * *",  // Cron 表达式
    None,         // 默认时区
    None,         // 默认超时
)?);

scheduler.add(ScheduledTask::new(
    Box::new(ReportTask),
    "0 9 * * 1",  // 每周一上午9点
    Some("Asia/Shanghai".to_string()),
    Some(std::time::Duration::from_secs(300)),
)?);

// 启动调度器
scheduler.run().await?;
```

### Cron 表达式

```
┌───────────── 分钟 (0 - 59)
│ ┌───────────── 小时 (0 - 23)
│ │ ┌───────────── 日期 (1 - 31)
│ │ │ ┌───────────── 月份 (1 - 12)
│ │ │ │ ┌───────────── 星期 (0 - 6) (周日=0)
│ │ │ │ │
* * * * *
```

常用表达式：

| 表达式 | 描述 |
|-------|------|
| `* * * * *` | 每分钟 |
| `0 * * * *` | 每小时 |
| `0 0 * * *` | 每天午夜 |
| `0 0 * * 0` | 每周日午夜 |
| `0 0 1 * *` | 每月1日午夜 |
| `0 9 * * 1-5` | 工作日上午9点 |
| `*/5 * * * *` | 每5分钟 |
| `0 */2 * * *` | 每2小时 |
| `0 9,18 * * *` | 每天9点和18点 |

## 任务示例

### 数据库备份

```rust
pub struct BackupTask {
    backup_path: String,
}

#[async_trait]
impl Task for BackupTask {
    fn name(&self) -> &'static str { "database_backup" }
    fn schedule(&self) -> &'static str { "0 2 * * *" }  // 每天凌晨2点
    
    async fn run(&self) -> Result<()> {
        let filename = format!(
            "{}/backup_{}.sql",
            self.backup_path,
            chrono::Utc::now().format("%Y%m%d_%H%M%S")
        );
        
        // 执行备份
        run_backup(&filename).await?;
        
        // 清理旧备份
        cleanup_old_backups(&self.backup_path, 7).await?;
        
        Ok(())
    }
}
```

### 发送报告

```rust
pub struct DailyReportTask {
    recipients: Vec<String>,
}

#[async_trait]
impl Task for DailyReportTask {
    fn name(&self) -> &'static str { "daily_report" }
    fn schedule(&self) -> &'static str { "0 8 * * 1-5" }  // 工作日早上8点
    
    async fn run(&self) -> Result<()> {
        let report = generate_daily_report().await?;
        
        for recipient in &self.recipients {
            send_report_email(recipient, &report).await?;
        }
        
        Ok(())
    }
}
```

### 缓存预热

```rust
pub struct CacheWarmupTask;

#[async_trait]
impl Task for CacheWarmupTask {
    fn name(&self) -> &'static str { "cache_warmup" }
    fn schedule(&self) -> &'static str { "0 6 * * *" }  // 每天早上6点
    
    async fn run(&self) -> Result<()> {
        // 预热热门数据
        warmup_popular_products().await?;
        warmup_categories().await?;
        warmup_user_preferences().await?;
        
        Ok(())
    }
}
```

## 配置

```yaml
# config/base.yaml
scheduler:
  enable: true
  timezone: "Asia/Shanghai"
```

## 与应用集成

```rust
use tenon_scheduler::{Scheduler, ScheduledTask};

#[tokio::main]
async fn main() -> Result<()> {
    // 加载配置
    let config = load_config()?;
    
    // 创建调度器
    let mut scheduler = Scheduler::new();
    
    // 注册任务
    scheduler.add(ScheduledTask::new(
        Box::new(CleanupTask),
        "0 0 * * *",
        None,
        None,
    )?);
    
    // 在后台运行调度器
    let scheduler_handle = tokio::spawn(async move {
        scheduler.run().await
    });
    
    // 启动 Web 服务器
    start_server(&config).await?;
    
    // 等待调度器
    scheduler_handle.await??;
    
    Ok(())
}
```

## 优雅关闭

```rust
use tokio::signal;

async fn run_with_shutdown(mut scheduler: Scheduler) -> Result<()> {
    let shutdown = async {
        signal::ctrl_c().await.expect("Failed to listen for ctrl-c");
    };
    
    tokio::select! {
        _ = scheduler.run() => {},
        _ = shutdown => {
            println!("Shutting down scheduler...");
            scheduler.stop();
        }
    }
    
    Ok(())
}
```

## 最佳实践

1. **幂等性**: 任务应该是幂等的
2. **超时设置**: 为长时间运行的任务设置超时
3. **错误处理**: 正确处理任务失败
4. **日志记录**: 记录任务执行状态
5. **监控**: 监控任务执行成功率和时长
