#![deny(missing_docs)]

//! Axum routers, DTOs, and SSR admin handlers for the bookstore service.

mod dto;
mod error;
mod routes;
mod templates;

pub use routes::{WebConfig, build_router};
