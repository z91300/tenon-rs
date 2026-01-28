//! Worker trait and context

use async_trait::async_trait;
use serde::{de::DeserializeOwned, Serialize};
use tenon_core::error::Result;

/// Context passed to workers during execution
#[derive(Clone)]
pub struct WorkerContext {
    /// Job ID
    pub job_id: String,
    /// Current attempt number (1-based)
    pub attempt: u32,
    /// Maximum attempts
    pub max_attempts: u32,
}

impl WorkerContext {
    /// Create a new worker context
    pub fn new(job_id: String, attempt: u32, max_attempts: u32) -> Self {
        Self {
            job_id,
            attempt,
            max_attempts,
        }
    }

    /// Check if this is the last attempt
    pub fn is_last_attempt(&self) -> bool {
        self.attempt >= self.max_attempts
    }

    /// Get remaining attempts
    pub fn remaining_attempts(&self) -> u32 {
        self.max_attempts.saturating_sub(self.attempt)
    }
}

/// Trait for background workers
#[async_trait]
pub trait Worker: Send + Sync {
    /// Arguments type for this worker
    type Args: Serialize + DeserializeOwned + Send + Sync;

    /// Worker name (used for routing jobs)
    fn name() -> &'static str
    where
        Self: Sized;

    /// Maximum retry attempts (default: 3)
    fn max_attempts() -> u32
    where
        Self: Sized,
    {
        3
    }

    /// Retry delay in seconds (default: exponential backoff)
    fn retry_delay(attempt: u32) -> u64
    where
        Self: Sized,
    {
        // Exponential backoff: 5s, 25s, 125s, etc.
        5u64.pow(attempt.min(5))
    }

    /// Queue name (default: "default")
    fn queue() -> &'static str
    where
        Self: Sized,
    {
        "default"
    }

    /// Priority (higher = more urgent, default: 0)
    fn priority() -> i32
    where
        Self: Sized,
    {
        0
    }

    /// Perform the work
    async fn perform(&self, ctx: WorkerContext, args: Self::Args) -> Result<()>;
}

/// Helper to create a job for a worker
pub fn enqueue<W: Worker>(args: W::Args) -> Result<tenon_core::traits::Job> {
    let args_json = serde_json::to_value(args)?;
    let job = tenon_core::traits::Job::new(W::name(), args_json)
        .max_attempts(W::max_attempts())
        .priority(W::priority());
    Ok(job)
}

/// Helper to create a delayed job
pub fn enqueue_in<W: Worker>(
    args: W::Args,
    delay: std::time::Duration,
) -> Result<tenon_core::traits::Job> {
    let args_json = serde_json::to_value(args)?;
    let job = tenon_core::traits::Job::new(W::name(), args_json)
        .max_attempts(W::max_attempts())
        .priority(W::priority())
        .delay(delay);
    Ok(job)
}
