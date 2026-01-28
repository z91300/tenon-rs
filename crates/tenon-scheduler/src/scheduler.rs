//! Scheduler for running tasks on a schedule

use crate::task::{ScheduledTask, Task};
use std::time::Duration;
use tenon_core::error::Result;
use tokio::sync::watch;

/// Scheduler for running tasks on a cron schedule
pub struct Scheduler {
    tasks: Vec<ScheduledTask>,
    check_interval: Duration,
}

impl Scheduler {
    /// Create a new scheduler
    pub fn new() -> Self {
        Self {
            tasks: Vec::new(),
            check_interval: Duration::from_secs(1),
        }
    }

    /// Set the check interval
    pub fn check_interval(mut self, interval: Duration) -> Self {
        self.check_interval = interval;
        self
    }

    /// Register a task
    pub fn register<T: Task + 'static>(&mut self, task: T) -> Result<()> {
        let name = task.name().to_string();
        let scheduled = ScheduledTask::new(Box::new(task))?;
        
        tracing::info!(
            "Registered scheduled task: {} (next run: {:?})",
            name,
            scheduled.next_run()
        );
        
        self.tasks.push(scheduled);
        Ok(())
    }

    /// Get number of registered tasks
    pub fn task_count(&self) -> usize {
        self.tasks.len()
    }

    /// Get task names
    pub fn task_names(&self) -> Vec<&str> {
        self.tasks.iter().map(|t| t.name()).collect()
    }

    /// Run the scheduler (blocking)
    pub async fn run(&mut self) -> Result<()> {
        let (shutdown_tx, shutdown_rx) = watch::channel(false);

        // Set up shutdown signal handler
        let shutdown_tx_clone = shutdown_tx.clone();
        tokio::spawn(async move {
            tokio::signal::ctrl_c().await.ok();
            tracing::info!("Scheduler shutdown signal received");
            shutdown_tx_clone.send(true).ok();
        });

        self.run_with_shutdown(shutdown_rx).await
    }

    /// Run the scheduler with external shutdown signal
    pub async fn run_with_shutdown(&mut self, mut shutdown: watch::Receiver<bool>) -> Result<()> {
        tracing::info!(
            "Starting scheduler with {} tasks",
            self.tasks.len()
        );

        loop {
            // Check for shutdown
            if *shutdown.borrow() {
                tracing::info!("Scheduler shutting down");
                break;
            }

            let now = chrono::Utc::now();

            // Check each task
            for task in &mut self.tasks {
                if task.should_run(now) {
                    // Run task in background
                    if let Err(e) = task.run().await {
                        tracing::error!("Task {} error: {}", task.name(), e);
                    }
                }
            }

            // Wait for next check
            tokio::select! {
                _ = tokio::time::sleep(self.check_interval) => {}
                _ = shutdown.changed() => {
                    if *shutdown.borrow() {
                        break;
                    }
                }
            }
        }

        Ok(())
    }

    /// Run tasks once (for testing)
    pub async fn tick(&mut self) -> Result<Vec<String>> {
        let now = chrono::Utc::now();
        let mut ran = Vec::new();

        for task in &mut self.tasks {
            if task.should_run(now) {
                ran.push(task.name().to_string());
                task.run().await?;
            }
        }

        Ok(ran)
    }
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::task::Task;
    use async_trait::async_trait;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;

    struct CountingTask {
        count: Arc<AtomicU32>,
    }

    #[async_trait]
    impl Task for CountingTask {
        fn name(&self) -> &str {
            "counting_task"
        }

        fn schedule(&self) -> &str {
            "* * * * * *" // Every second
        }

        async fn run(&self) -> Result<()> {
            self.count.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }

    #[tokio::test]
    async fn test_register_task() {
        let mut scheduler = Scheduler::new();
        let count = Arc::new(AtomicU32::new(0));
        
        scheduler.register(CountingTask { count: count.clone() }).unwrap();
        
        assert_eq!(scheduler.task_count(), 1);
        assert!(scheduler.task_names().contains(&"counting_task"));
    }
}
