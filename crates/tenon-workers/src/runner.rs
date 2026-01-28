//! Worker runner for processing jobs

use crate::registry::WorkerRegistry;
use std::sync::Arc;
use std::time::Duration;
use tenon_core::error::Result;
use tenon_core::traits::{Job, JobStatus, QueueBackend};
use tokio::sync::watch;

/// Configuration for the worker runner
#[derive(Debug, Clone)]
pub struct RunnerConfig {
    /// Queues to process
    pub queues: Vec<String>,
    /// Number of concurrent workers
    pub concurrency: usize,
    /// Poll interval when queue is empty
    pub poll_interval: Duration,
    /// Shutdown timeout
    pub shutdown_timeout: Duration,
}

impl Default for RunnerConfig {
    fn default() -> Self {
        Self {
            queues: vec!["default".to_string()],
            concurrency: 4,
            poll_interval: Duration::from_secs(1),
            shutdown_timeout: Duration::from_secs(30),
        }
    }
}

/// Worker runner that processes jobs from a queue
pub struct WorkerRunner {
    queue: Arc<dyn QueueBackend>,
    registry: Arc<WorkerRegistry>,
    config: RunnerConfig,
}

impl WorkerRunner {
    /// Create a new worker runner
    pub fn new(
        queue: Arc<dyn QueueBackend>,
        registry: WorkerRegistry,
        config: RunnerConfig,
    ) -> Self {
        Self {
            queue,
            registry: Arc::new(registry),
            config,
        }
    }

    /// Run the worker (blocking)
    pub async fn run(&self) -> Result<()> {
        let (shutdown_tx, shutdown_rx) = watch::channel(false);

        // Set up shutdown signal handler
        let shutdown_tx_clone = shutdown_tx.clone();
        tokio::spawn(async move {
            tokio::signal::ctrl_c().await.ok();
            tracing::info!("Shutdown signal received");
            shutdown_tx_clone.send(true).ok();
        });

        self.run_with_shutdown(shutdown_rx).await
    }

    /// Run the worker with external shutdown signal
    pub async fn run_with_shutdown(&self, mut shutdown: watch::Receiver<bool>) -> Result<()> {
        tracing::info!(
            "Starting worker runner with {} workers on queues: {:?}",
            self.config.concurrency,
            self.config.queues
        );

        let mut handles = Vec::new();

        for i in 0..self.config.concurrency {
            let queue = self.queue.clone();
            let registry = self.registry.clone();
            let queues = self.config.queues.clone();
            let poll_interval = self.config.poll_interval;
            let mut shutdown = shutdown.clone();

            let handle = tokio::spawn(async move {
                tracing::debug!("Worker {} started", i);

                loop {
                    // Check for shutdown
                    if *shutdown.borrow() {
                        tracing::debug!("Worker {} shutting down", i);
                        break;
                    }

                    // Try to get a job from any queue
                    let mut found_job = false;
                    for queue_name in &queues {
                        match queue.pop(queue_name).await {
                            Ok(Some(job)) => {
                                found_job = true;
                                Self::process_job(&queue, &registry, job).await;
                            }
                            Ok(None) => {}
                            Err(e) => {
                                tracing::error!("Error popping job: {}", e);
                            }
                        }
                    }

                    // If no job found, wait before polling again
                    if !found_job {
                        tokio::select! {
                            _ = tokio::time::sleep(poll_interval) => {}
                            _ = shutdown.changed() => {
                                if *shutdown.borrow() {
                                    break;
                                }
                            }
                        }
                    }
                }
            });

            handles.push(handle);
        }

        // Wait for shutdown signal
        shutdown.changed().await.ok();

        // Wait for workers to finish
        tracing::info!("Waiting for workers to finish...");
        let timeout = tokio::time::timeout(
            self.config.shutdown_timeout,
            futures::future::join_all(handles),
        );

        match timeout.await {
            Ok(_) => tracing::info!("All workers finished"),
            Err(_) => tracing::warn!("Shutdown timeout - some workers may not have finished"),
        }

        Ok(())
    }

    /// Process a single job
    async fn process_job(
        queue: &Arc<dyn QueueBackend>,
        registry: &Arc<WorkerRegistry>,
        mut job: Job,
    ) {
        let job_id = job.id.clone();
        let worker_name = job.worker.clone();

        tracing::info!(
            "Processing job {} (worker: {}, attempt: {}/{})",
            job_id,
            worker_name,
            job.attempts,
            job.max_attempts
        );

        match registry.execute(&job).await {
            Ok(()) => {
                tracing::info!("Job {} completed successfully", job_id);
                job.status = JobStatus::Completed;
                if let Err(e) = queue.update(&job).await {
                    tracing::error!("Failed to update job status: {}", e);
                }
            }
            Err(e) => {
                tracing::error!("Job {} failed: {}", job_id, e);
                job.error = Some(e.to_string());

                if job.attempts < job.max_attempts {
                    // Retry with backoff
                    let worker = registry.get(&worker_name);
                    let delay = worker
                        .map(|w| w.retry_delay(job.attempts))
                        .unwrap_or(5u64.pow(job.attempts.min(5)));

                    tracing::info!(
                        "Retrying job {} in {} seconds (attempt {}/{})",
                        job_id,
                        delay,
                        job.attempts + 1,
                        job.max_attempts
                    );

                    job.status = JobStatus::Pending;
                    job.delay = Some(Duration::from_secs(delay));

                    if let Err(e) = queue.push(job).await {
                        tracing::error!("Failed to requeue job: {}", e);
                    }
                } else {
                    tracing::error!(
                        "Job {} failed permanently after {} attempts",
                        job_id,
                        job.max_attempts
                    );
                    job.status = JobStatus::Failed;
                    if let Err(e) = queue.update(&job).await {
                        tracing::error!("Failed to update job status: {}", e);
                    }
                }
            }
        }
    }

    /// Process a single job (for testing)
    pub async fn process_one(&self, queue_name: &str) -> Result<bool> {
        if let Some(job) = self.queue.pop(queue_name).await? {
            Self::process_job(&self.queue, &self.registry, job).await;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}
