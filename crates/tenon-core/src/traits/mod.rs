//! Backend trait definitions for pluggable components

mod cache;
mod mailer;
mod queue;
mod storage;
mod task;

pub use cache::{CacheBackend, CacheBackendExt};
pub use mailer::{Attachment, Email, MailerBackend};
pub use queue::{Job, JobStatus, QueueBackend};
pub use storage::{PresignedUrlBackend, StorageBackend};
pub use task::{CliTask, TaskRegistry};