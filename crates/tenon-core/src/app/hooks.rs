//! Application lifecycle hooks

use crate::app::AppContext;
use crate::error::Result;
use async_trait::async_trait;
use salvo::Router;

/// Application lifecycle hooks
#[async_trait]
pub trait Hooks: Send + Sync {
    /// Called before the application starts
    async fn before_run(&self, _ctx: &mut AppContext) -> Result<()> {
        Ok(())
    }

    /// Called after routes are configured, allows modification
    async fn after_routes(&self, router: Router) -> Result<Router> {
        Ok(router)
    }

    /// Called when the application is shutting down
    async fn on_shutdown(&self) -> Result<()> {
        Ok(())
    }
}

/// Default hooks implementation
pub struct DefaultHooks;

#[async_trait]
impl Hooks for DefaultHooks {}
