//! Worker registry for managing workers

use crate::worker::{Worker, WorkerContext};
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use tenon_core::error::{AppError, Result};
use tenon_core::traits::Job;

/// Type-erased worker executor
#[async_trait]
pub trait WorkerExecutor: Send + Sync {
    /// Execute the worker with the given job
    async fn execute(&self, ctx: WorkerContext, args: serde_json::Value) -> Result<()>;
    
    /// Get max attempts
    fn max_attempts(&self) -> u32;
    
    /// Get retry delay for given attempt
    fn retry_delay(&self, attempt: u32) -> u64;
}

/// Wrapper to make Worker trait object-safe
struct WorkerWrapper<W: Worker> {
    worker: W,
}

#[async_trait]
impl<W: Worker + 'static> WorkerExecutor for WorkerWrapper<W> {
    async fn execute(&self, ctx: WorkerContext, args: serde_json::Value) -> Result<()> {
        let typed_args: W::Args = serde_json::from_value(args)
            .map_err(|e| AppError::Worker(format!("Failed to deserialize args: {}", e)))?;
        self.worker.perform(ctx, typed_args).await
    }
    
    fn max_attempts(&self) -> u32 {
        W::max_attempts()
    }
    
    fn retry_delay(&self, attempt: u32) -> u64 {
        W::retry_delay(attempt)
    }
}

/// Registry for workers
pub struct WorkerRegistry {
    workers: HashMap<String, Arc<dyn WorkerExecutor>>,
}

impl WorkerRegistry {
    /// Create a new worker registry
    pub fn new() -> Self {
        Self {
            workers: HashMap::new(),
        }
    }

    /// Register a worker
    pub fn register<W: Worker + 'static>(&mut self, worker: W) {
        let name = W::name().to_string();
        let wrapper = WorkerWrapper { worker };
        self.workers.insert(name, Arc::new(wrapper));
        tracing::info!("Registered worker: {}", W::name());
    }

    /// Get a worker by name
    pub fn get(&self, name: &str) -> Option<Arc<dyn WorkerExecutor>> {
        self.workers.get(name).cloned()
    }

    /// Check if a worker is registered
    pub fn has(&self, name: &str) -> bool {
        self.workers.contains_key(name)
    }

    /// List all registered workers
    pub fn list(&self) -> Vec<&str> {
        self.workers.keys().map(|s| s.as_str()).collect()
    }

    /// Execute a job using the appropriate worker
    pub async fn execute(&self, job: &Job) -> Result<()> {
        let worker = self.get(&job.worker)
            .ok_or_else(|| AppError::Worker(format!("Unknown worker: {}", job.worker)))?;

        let ctx = WorkerContext::new(
            job.id.clone(),
            job.attempts,
            job.max_attempts,
        );

        worker.execute(ctx, job.args.clone()).await
    }
}

impl Default for WorkerRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize)]
    struct TestArgs {
        message: String,
    }

    struct TestWorker;

    #[async_trait]
    impl Worker for TestWorker {
        type Args = TestArgs;

        fn name() -> &'static str {
            "test_worker"
        }

        async fn perform(&self, _ctx: WorkerContext, args: Self::Args) -> Result<()> {
            tracing::info!("TestWorker received: {}", args.message);
            Ok(())
        }
    }

    #[tokio::test]
    async fn test_register_and_execute() {
        let mut registry = WorkerRegistry::new();
        registry.register(TestWorker);

        assert!(registry.has("test_worker"));
        assert!(!registry.has("unknown_worker"));

        let job = Job::new("test_worker", serde_json::json!({"message": "hello"}));
        let result = registry.execute(&job).await;
        assert!(result.is_ok());
    }

    #[test]
    fn test_list_workers() {
        let mut registry = WorkerRegistry::new();
        registry.register(TestWorker);

        let workers = registry.list();
        assert!(workers.contains(&"test_worker"));
    }
}
