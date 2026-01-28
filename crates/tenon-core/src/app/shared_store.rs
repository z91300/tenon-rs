//! Shared store mechanism for storing and retrieving shared resources

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::{Arc, RwLock, PoisonError};

use crate::error::{AppError, Result};

/// A shared store for storing and retrieving resources by type (thread-safe)
#[derive(Debug, Default)]
pub struct SharedStore {
    resources: RwLock<HashMap<TypeId, Arc<dyn Any + Send + Sync>>>,
}

impl SharedStore {
    /// Create a new shared store
    pub fn new() -> Self {
        Self {
            resources: RwLock::new(HashMap::new()),
        }
    }

    /// Insert a resource into the store
    pub fn insert<T: Send + Sync + 'static>(&self, resource: T) -> Result<()> {
        let type_id = TypeId::of::<T>();
        self.resources
            .write()
            .map_err(|e: PoisonError<_>| AppError::Internal(format!("SharedStore lock poisoned: {}", e)))?
            .insert(type_id, Arc::new(resource));
        Ok(())
    }

    /// Insert an Arc-wrapped resource into the store
    pub fn insert_arc<T: Send + Sync + 'static>(&self, resource: Arc<T>) -> Result<()> {
        let type_id = TypeId::of::<T>();
        self.resources
            .write()
            .map_err(|e: PoisonError<_>| AppError::Internal(format!("SharedStore lock poisoned: {}", e)))?
            .insert(type_id, resource);
        Ok(())
    }

    /// Get a resource from the store
    pub fn get<T: Send + Sync + 'static>(&self) -> Result<Option<Arc<T>>> {
        let type_id = TypeId::of::<T>();
        let guard = self.resources
            .read()
            .map_err(|e: PoisonError<_>| AppError::Internal(format!("SharedStore lock poisoned: {}", e)))?;
        
        Ok(guard
            .get(&type_id)
            .and_then(|resource| resource.clone().downcast::<T>().ok()))
    }

    /// Check if a resource exists in the store
    pub fn contains<T: Send + Sync + 'static>(&self) -> Result<bool> {
        let type_id = TypeId::of::<T>();
        let guard = self.resources
            .read()
            .map_err(|e: PoisonError<_>| AppError::Internal(format!("SharedStore lock poisoned: {}", e)))?;
        Ok(guard.contains_key(&type_id))
    }

    /// Remove a resource from the store
    pub fn remove<T: Send + Sync + 'static>(&self) -> Result<Option<Arc<T>>> {
        let type_id = TypeId::of::<T>();
        let removed = self.resources
            .write()
            .map_err(|e: PoisonError<_>| AppError::Internal(format!("SharedStore lock poisoned: {}", e)))?
            .remove(&type_id);
        Ok(removed.and_then(|resource| resource.downcast::<T>().ok()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert_and_get() {
        let store = SharedStore::new();
        store.insert(42i32).unwrap();

        let value = store.get::<i32>().unwrap();
        assert_eq!(value.as_deref(), Some(&42));
    }

    #[test]
    fn test_insert_arc() {
        let store = SharedStore::new();
        let arc_value = Arc::new(String::from("hello"));
        store.insert_arc(arc_value.clone()).unwrap();

        let value = store.get::<String>().unwrap();
        assert_eq!(value.as_deref(), Some(&String::from("hello")));
    }

    #[test]
    fn test_contains() {
        let store = SharedStore::new();
        store.insert(42i32).unwrap();

        assert!(store.contains::<i32>().unwrap());
        assert!(!store.contains::<String>().unwrap());
    }

    #[test]
    fn test_remove() {
        let store = SharedStore::new();
        store.insert(42i32).unwrap();

        let value = store.remove::<i32>().unwrap();
        assert_eq!(value.as_deref(), Some(&42));
        assert!(!store.contains::<i32>().unwrap());
    }
}
