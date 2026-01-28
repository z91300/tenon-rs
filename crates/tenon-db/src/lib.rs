//! # tenon-db
//!
//! Database support for the Tenon web framework.
//!
//! Features:
//! - Connection pool management via SeaORM
//! - Migration system with SQL files
//! - AppContext with database support

mod context;
mod migration;
mod pool;

pub use context::DbAppContext;
pub use migration::{generate_migration, Migration, Migrator};
pub use pool::DatabasePool;

// Re-export SeaORM types
pub use sea_orm::{
    self, ActiveModelTrait, ColumnTrait, Condition, ConnectOptions, ConnectionTrait, Database,
    DatabaseBackend, DatabaseConnection, DbErr, EntityTrait, FromQueryResult, IntoActiveModel,
    ModelTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, QueryTrait, Statement,
    TransactionTrait,
};

// Re-export core types
pub use tenon_core::error::{AppError, Result};
