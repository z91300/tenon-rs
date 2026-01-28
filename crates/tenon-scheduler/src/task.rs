//! Scheduled task trait

use async_trait::async_trait;
use cron::Schedule;
use std::str::FromStr;
use tenon_core::error::{AppError, Result};

/// Trait for scheduled tasks
#[async_trait]
pub trait Task: Send + Sync {
    /// Task name
    fn name(&self) -> &str;

    /// Cron expression (e.g., "0 0 * * * *" for every hour)
    fn schedule(&self) -> &str;

    /// Execute the task
    async fn run(&self) -> Result<()>;

    /// Whether the task is enabled
    fn enabled(&self) -> bool {
        true
    }

    /// Timeout in seconds (default: 300)
    fn timeout_secs(&self) -> u64 {
        300
    }
}

/// A scheduled task with its parsed schedule
pub struct ScheduledTask {
    task: Box<dyn Task>,
    schedule: Schedule,
    last_run: Option<chrono::DateTime<chrono::Utc>>,
}

impl ScheduledTask {
    /// Create a new scheduled task
    pub fn new(task: Box<dyn Task>) -> Result<Self> {
        let schedule_str = task.schedule();
        let schedule = Schedule::from_str(schedule_str)
            .map_err(|e| AppError::Task(format!("Invalid cron expression '{}': {}", schedule_str, e)))?;

        Ok(Self {
            task,
            schedule,
            last_run: None,
        })
    }

    /// Get the task name
    pub fn name(&self) -> &str {
        self.task.name()
    }

    /// Get the cron schedule
    pub fn schedule(&self) -> &Schedule {
        &self.schedule
    }

    /// Check if the task is enabled
    pub fn enabled(&self) -> bool {
        self.task.enabled()
    }

    /// Get the next scheduled time
    pub fn next_run(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.schedule.upcoming(chrono::Utc).next()
    }

    /// Check if the task should run now
    pub fn should_run(&self, now: chrono::DateTime<chrono::Utc>) -> bool {
        if !self.enabled() {
            return false;
        }

        // Get the next scheduled time after last_run (or beginning of time)
        let after = self.last_run.unwrap_or(chrono::DateTime::<chrono::Utc>::MIN_UTC);
        
        if let Some(next) = self.schedule.after(&after).next() {
            next <= now
        } else {
            false
        }
    }

    /// Run the task
    pub async fn run(&mut self) -> Result<()> {
        if !self.enabled() {
            return Ok(());
        }

        let timeout = std::time::Duration::from_secs(self.task.timeout_secs());
        
        tracing::info!("Running scheduled task: {}", self.name());
        let start = std::time::Instant::now();

        let result = tokio::time::timeout(timeout, self.task.run()).await;

        let elapsed = start.elapsed();
        self.last_run = Some(chrono::Utc::now());

        match result {
            Ok(Ok(())) => {
                tracing::info!(
                    "Task {} completed in {:?}",
                    self.name(),
                    elapsed
                );
                Ok(())
            }
            Ok(Err(e)) => {
                tracing::error!("Task {} failed: {}", self.name(), e);
                Err(e)
            }
            Err(_) => {
                let err = AppError::Task(format!(
                    "Task {} timed out after {:?}",
                    self.name(),
                    timeout
                ));
                tracing::error!("{}", err);
                Err(err)
            }
        }
    }

    /// Get the last run time
    pub fn last_run(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.last_run
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestTask {
        name: String,
        schedule: String,
    }

    #[async_trait]
    impl Task for TestTask {
        fn name(&self) -> &str {
            &self.name
        }

        fn schedule(&self) -> &str {
            &self.schedule
        }

        async fn run(&self) -> Result<()> {
            Ok(())
        }
    }

    #[test]
    fn test_parse_cron() {
        let task = TestTask {
            name: "test".into(),
            schedule: "0 0 * * * *".into(), // Every hour
        };

        let scheduled = ScheduledTask::new(Box::new(task));
        assert!(scheduled.is_ok());
    }

    #[test]
    fn test_invalid_cron() {
        let task = TestTask {
            name: "test".into(),
            schedule: "invalid".into(),
        };

        let scheduled = ScheduledTask::new(Box::new(task));
        assert!(scheduled.is_err());
    }

    #[test]
    fn test_next_run() {
        let task = TestTask {
            name: "test".into(),
            schedule: "0 0 * * * *".into(), // Every hour
        };

        let scheduled = ScheduledTask::new(Box::new(task)).unwrap();
        assert!(scheduled.next_run().is_some());
    }
}
