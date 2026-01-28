//! Queue backend trait for background jobs

use crate::error::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Job status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum JobStatus {
    /// Job is waiting to be processed
    Pending,
    /// Job is currently being processed
    Processing,
    /// Job completed successfully
    Completed,
    /// Job failed
    Failed,
    /// Job was cancelled
    Cancelled,
}

/// A job in the queue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    /// Unique job ID
    pub id: String,
    /// Worker name that should process this job
    pub worker: String,
    /// Job arguments as JSON
    pub args: serde_json::Value,
    /// Job status
    pub status: JobStatus,
    /// Number of retry attempts
    pub attempts: u32,
    /// Maximum retry attempts
    pub max_attempts: u32,
    /// Job priority (higher = more urgent)
    pub priority: i32,
    /// Delay before processing
    pub delay: Option<Duration>,
    /// When the job was created
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// When the job was last updated
    pub updated_at: chrono::DateTime<chrono::Utc>,
    /// Error message if failed
    pub error: Option<String>,
}

impl Job {
    /// Create a new job
    pub fn new(worker: impl Into<String>, args: serde_json::Value) -> Self {
        let now = chrono::Utc::now();
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            worker: worker.into(),
            args,
            status: JobStatus::Pending,
            attempts: 0,
            max_attempts: 3,
            priority: 0,
            delay: None,
            created_at: now,
            updated_at: now,
            error: None,
        }
    }

    /// Set the maximum number of retry attempts
    pub fn max_attempts(mut self, max: u32) -> Self {
        self.max_attempts = max;
        self
    }

    /// Set the job priority
    pub fn priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }

    /// Set a delay before processing
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = Some(delay);
        self
    }
}

/// Queue backend trait for pluggable queue implementations
#[async_trait]
pub trait QueueBackend: Send + Sync {
    /// Push a job to the queue
    async fn push(&self, job: Job) -> Result<()>;

    /// Pop the next job from the queue
    async fn pop(&self, queue: &str) -> Result<Option<Job>>;

    /// Update a job's status
    async fn update(&self, job: &Job) -> Result<()>;

    /// Get a job by ID
    async fn get(&self, id: &str) -> Result<Option<Job>>;

    /// Delete a job
    async fn delete(&self, id: &str) -> Result<()>;

    /// Get the queue length
    async fn len(&self, queue: &str) -> Result<usize>;

    /// Check if the queue is empty
    async fn is_empty(&self, queue: &str) -> Result<bool> {
        Ok(self.len(queue).await? == 0)
    }
}
