//! # tenon-macros
//!
//! Procedural macros for the Tenon web framework.
//!
//! This crate provides derive macros and attribute macros to reduce boilerplate.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

/// Derive macro for implementing the Worker trait boilerplate
/// 
/// Example:
/// ```ignore
/// #[derive(Worker)]
/// #[worker(name = "send_email", queue = "emails", max_attempts = 5)]
/// struct SendEmailWorker;
/// ```
#[proc_macro_derive(Worker, attributes(worker))]
pub fn derive_worker(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    // Parse attributes (simplified - would need proper attribute parsing in production)
    let worker_name = format!("{}", name).to_lowercase();

    let expanded = quote! {
        impl #name {
            pub fn worker_name() -> &'static str {
                #worker_name
            }
        }
    };

    TokenStream::from(expanded)
}

/// Derive macro for implementing the Task trait boilerplate
/// 
/// Example:
/// ```ignore
/// #[derive(Task)]
/// #[task(name = "cleanup", schedule = "0 0 * * * *")]
/// struct CleanupTask;
/// ```
#[proc_macro_derive(Task, attributes(task))]
pub fn derive_task(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    let task_name = format!("{}", name).to_lowercase();

    let expanded = quote! {
        impl #name {
            pub fn task_name() -> &'static str {
                #task_name
            }
        }
    };

    TokenStream::from(expanded)
}
