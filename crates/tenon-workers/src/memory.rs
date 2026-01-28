//! In-memory queue backend

use async_trait::async_trait;
use std::collections::{BinaryHeap, HashMap};
use std::cmp::Ordering;
use tenon_core::error::Result;
use tenon_core::traits::{Job, JobStatus, QueueBackend};
use tokio::sync::RwLock;

/// Job wrapper for priority queue ordering
#[derive(Clone)]
struct PriorityJob {
    job: Job,
    ready_at: chrono::DateTime<chrono::Utc>,
}

impl PartialEq for PriorityJob {
    fn eq(&self, other: &Self) -> bool {
        self.job.id == other.job.id
    }
}

impl Eq for PriorityJob {}

impl PartialOrd for PriorityJob {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PriorityJob {
    fn cmp(&self, other: &Self) -> Ordering {
        // Higher priority first (max-heap), then earlier ready time
        // For max-heap: job with higher priority should be "greater"
        match self.job.priority.cmp(&other.job.priority) {
            Ordering::Equal => {
                // For equal priority, prefer earlier ready time (reverse comparison)
                other.ready_at.cmp(&self.ready_at)
            }
            ord => ord,
        }
    }
}

/// In-memory queue with priority support
pub struct MemoryQueue {
    /// Jobs waiting to be processed (by queue name)
    pending: RwLock<HashMap<String, BinaryHeap<PriorityJob>>>,
    /// All jobs by ID (for lookup and updates)
    jobs: RwLock<HashMap<String, Job>>,
}

impl MemoryQueue {
    /// Create a new in-memory queue
    pub fn new() -> Self {
        Self {
            pending: RwLock::new(HashMap::new()),
            jobs: RwLock::new(HashMap::new()),
        }
    }
}

impl Default for MemoryQueue {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl QueueBackend for MemoryQueue {
    async fn push(&self, job: Job) -> Result<()> {
        let queue_name = job.worker.clone();
        let ready_at = if let Some(delay) = job.delay {
            chrono::Utc::now() + chrono::Duration::from_std(delay).unwrap_or_default()
        } else {
            chrono::Utc::now()
        };

        let priority_job = PriorityJob {
            job: job.clone(),
            ready_at,
        };

        // Store job
        self.jobs.write().await.insert(job.id.clone(), job);

        // Add to queue
        let mut pending = self.pending.write().await;
        pending
            .entry(queue_name)
            .or_insert_with(BinaryHeap::new)
            .push(priority_job);

        Ok(())
    }

    async fn pop(&self, queue: &str) -> Result<Option<Job>> {
        let now = chrono::Utc::now();
        let mut pending = self.pending.write().await;

        if let Some(heap) = pending.get_mut(queue) {
            // Find a ready job
            while let Some(priority_job) = heap.peek() {
                if priority_job.ready_at <= now {
                    let priority_job = heap.pop().unwrap();
                    let mut job = priority_job.job;
                    job.status = JobStatus::Processing;
                    job.attempts += 1;
                    job.updated_at = now;

                    // Update stored job
                    self.jobs.write().await.insert(job.id.clone(), job.clone());

                    return Ok(Some(job));
                } else {
                    // No ready jobs
                    break;
                }
            }
        }

        Ok(None)
    }

    async fn update(&self, job: &Job) -> Result<()> {
        let mut job = job.clone();
        job.updated_at = chrono::Utc::now();
        self.jobs.write().await.insert(job.id.clone(), job);
        Ok(())
    }

    async fn get(&self, id: &str) -> Result<Option<Job>> {
        Ok(self.jobs.read().await.get(id).cloned())
    }

    async fn delete(&self, id: &str) -> Result<()> {
        self.jobs.write().await.remove(id);
        // Note: We don't remove from pending heap as it's already popped
        Ok(())
    }

    async fn len(&self, queue: &str) -> Result<usize> {
        Ok(self
            .pending
            .read()
            .await
            .get(queue)
            .map(|h| h.len())
            .unwrap_or(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_push_pop() {
        let queue = MemoryQueue::new();

        let job = Job::new("test_worker", serde_json::json!({"key": "value"}));
        queue.push(job.clone()).await.unwrap();

        let popped = queue.pop("test_worker").await.unwrap();
        assert!(popped.is_some());
        assert_eq!(popped.unwrap().worker, "test_worker");
    }

    #[tokio::test]
    async fn test_priority() {
        let queue = MemoryQueue::new();

        let low_priority = Job::new("test_worker", serde_json::json!({})).priority(0);
        let high_priority = Job::new("test_worker", serde_json::json!({})).priority(10);

        queue.push(low_priority).await.unwrap();
        queue.push(high_priority).await.unwrap();

        // High priority should come first
        let first = queue.pop("test_worker").await.unwrap().unwrap();
        assert_eq!(first.priority, 10);

        let second = queue.pop("test_worker").await.unwrap().unwrap();
        assert_eq!(second.priority, 0);
    }

    #[tokio::test]
    async fn test_delayed_job() {
        let queue = MemoryQueue::new();

        let job = Job::new("test_worker", serde_json::json!({}))
            .delay(std::time::Duration::from_secs(1));
        queue.push(job).await.unwrap();

        // Should not be ready yet
        let popped = queue.pop("test_worker").await.unwrap();
        assert!(popped.is_none());

        // Wait and try again
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        let popped = queue.pop("test_worker").await.unwrap();
        assert!(popped.is_some());
    }

    #[tokio::test]
    async fn test_queue_len() {
        let queue = MemoryQueue::new();

        assert_eq!(queue.len("test_worker").await.unwrap(), 0);

        queue.push(Job::new("test_worker", serde_json::json!({}))).await.unwrap();
        queue.push(Job::new("test_worker", serde_json::json!({}))).await.unwrap();

        assert_eq!(queue.len("test_worker").await.unwrap(), 2);
    }
}
