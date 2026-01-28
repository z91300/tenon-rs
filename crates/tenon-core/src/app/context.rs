//! Application context

use crate::app::SharedStore;
use crate::error::Result;
use std::sync::Arc;

/// Application context - holds all shared resources
/// 
/// This is a minimal context that doesn't depend on config or database.
/// The full `AppContext` with database support is in `tenon-db`.
#[derive(Clone)]
pub struct AppContext {
    /// Shared store for custom resources
    pub store: Arc<SharedStore>,
}

impl AppContext {
    /// Create a new application context
    pub fn new() -> Self {
        Self {
            store: Arc::new(SharedStore::new()),
        }
    }

    /// Insert a resource into the shared store
    pub fn insert<T: Send + Sync + 'static>(&self, resource: T) -> Result<()> {
        self.store.insert(resource)
    }

    /// Get a resource from the shared store
    pub fn get<T: Send + Sync + 'static>(&self) -> Result<Option<Arc<T>>> {
        self.store.get()
    }
}

impl Default for AppContext {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_context_insert_get_resource() {
        let ctx = AppContext::new();
        
        ctx.insert("test_string".to_string()).unwrap();
        let retrieved = ctx.get::<String>().unwrap();
        assert!(retrieved.is_some());
        assert_eq!(*retrieved.unwrap(), "test_string");
    }

    #[test]
    fn test_app_context_get_missing_resource() {
        let ctx = AppContext::new();
        
        let missing = ctx.get::<i32>().unwrap();
        assert!(missing.is_none());
    }
}
