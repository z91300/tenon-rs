//! Route registration macros and utilities

/// Macro to define a controller with automatic route registration
#[macro_export]
macro_rules! controller {
    ($name:ident, $path:expr, { $($method:ident $route:expr => $handler:expr),* $(,)? }) => {
        pub mod $name {
            use super::*;
            use $crate::salvo::prelude::*;

            pub fn routes() -> Router {
                Router::with_path($path)
                    $(
                        .push(Router::with_path($route).$method($handler))
                    )*
            }
        }
    };
}

/// Macro to combine multiple route modules
#[macro_export]
macro_rules! routes {
    ($($module:ident),* $(,)?) => {{
        let mut router = $crate::salvo::prelude::Router::new();
        $(
            router = router.push($module::routes());
        )*
        router
    }};
}

/// Macro for CRUD routes
#[macro_export]
macro_rules! crud_routes {
    ($path:expr, $controller:ident) => {{
        use $crate::salvo::prelude::*;
        Router::with_path($path)
            .get($controller::index)
            .post($controller::create)
            .push(
                Router::with_path("<id>")
                    .get($controller::show)
                    .put($controller::update)
                    .delete($controller::destroy),
            )
    }};
}
