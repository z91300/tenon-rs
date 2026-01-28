//! # tenon-workers
//!
//! Background job processing for the Tenon web framework.
//!
//! Features:
//! - Memory queue backend
//! - Job priorities and delayed execution
//! - Retry logic with exponential backoff
//! - Worker registration and execution

mod memory;
mod registry;
mod runner;
mod worker;

pub use memory::MemoryQueue;
pub use registry::WorkerRegistry;
pub use runner::{RunnerConfig, WorkerRunner};
pub use worker::{Worker, WorkerContext, enqueue, enqueue_in};

// Re-export queue types from core
pub use tenon_core::traits::{Job, JobStatus, QueueBackend};
pub use tenon_core::error::{AppError, Result};

use std::sync::Arc;
use tenon_config::QueueConfig;

/// Create a queue instance from configuration
pub fn create_queue(config: &QueueConfig) -> Result<Arc<MemoryQueue>> {
    match config.backend.as_str() {
        "memory" => Ok(Arc::new(MemoryQueue::new())),
        backend => Err(AppError::config(format!("Unknown queue backend: {}", backend))),
    }
}
