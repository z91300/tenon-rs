//! CLI Task trait for runnable one-off tasks

use async_trait::async_trait;
use crate::error::Result;

/// Trait for CLI-runnable tasks
///
/// Tasks are one-off operations that can be run via `tenon task <name>`.
/// They're useful for maintenance operations, data imports, etc.
///
/// # Example
/// ```ignore
/// use tenon::prelude::*;
///
/// pub struct SeedDatabaseTask;
///
/// #[async_trait]
/// impl CliTask for SeedDatabaseTask {
///     fn name(&self) -> &str {
///         "seed"
///     }
///
///     fn description(&self) -> &str {
///         "Seed the database with initial data"
///     }
///
///     async fn run(&self, args: Vec<String>) -> Result<()> {
///         // Task implementation
///         Ok(())
///     }
/// }
/// ```
#[async_trait]
pub trait CliTask: Send + Sync {
    /// Task name (used as the CLI argument)
    fn name(&self) -> &str;

    /// Task description (shown in help)
    fn description(&self) -> &str {
        "No description"
    }

    /// Execute the task with provided arguments
    async fn run(&self, args: Vec<String>) -> Result<()>;
}

/// Task registry for managing CLI tasks
pub struct TaskRegistry {
    tasks: Vec<Box<dyn CliTask>>,
}

impl TaskRegistry {
    /// Create a new empty registry
    pub fn new() -> Self {
        Self { tasks: vec![] }
    }

    /// Register a task
    pub fn register<T: CliTask + 'static>(&mut self, task: T) -> &mut Self {
        self.tasks.push(Box::new(task));
        self
    }

    /// Get a task by name
    pub fn get(&self, name: &str) -> Option<&dyn CliTask> {
        self.tasks.iter().find(|t| t.name() == name).map(|t| t.as_ref())
    }

    /// List all registered tasks
    pub fn list(&self) -> Vec<(&str, &str)> {
        self.tasks
            .iter()
            .map(|t| (t.name(), t.description()))
            .collect()
    }

    /// Run a task by name
    pub async fn run(&self, name: &str, args: Vec<String>) -> Result<()> {
        match self.get(name) {
            Some(task) => task.run(args).await,
            None => Err(crate::error::AppError::Task(format!("Task '{}' not found", name))),
        }
    }
}

impl Default for TaskRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestTask;

    #[async_trait]
    impl CliTask for TestTask {
        fn name(&self) -> &str {
            "test"
        }

        fn description(&self) -> &str {
            "A test task"
        }

        async fn run(&self, _args: Vec<String>) -> Result<()> {
            Ok(())
        }
    }

    #[test]
    fn test_register_task() {
        let mut registry = TaskRegistry::new();
        registry.register(TestTask);
        
        assert!(registry.get("test").is_some());
        assert!(registry.get("unknown").is_none());
    }

    #[test]
    fn test_list_tasks() {
        let mut registry = TaskRegistry::new();
        registry.register(TestTask);
        
        let tasks = registry.list();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0], ("test", "A test task"));
    }

    #[tokio::test]
    async fn test_run_task() {
        let mut registry = TaskRegistry::new();
        registry.register(TestTask);
        
        let result = registry.run("test", vec![]).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_run_unknown_task() {
        let registry = TaskRegistry::new();
        let result = registry.run("unknown", vec![]).await;
        assert!(result.is_err());
    }
}
