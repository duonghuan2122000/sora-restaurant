mod app;
pub mod audit;
mod config;
pub mod console;
pub mod events;
pub mod http;
pub mod models;
pub mod routes;
pub mod services;
pub mod testing;

#[path = "../database/seeders/mod.rs"]
pub mod seeders;

pub use app::configure;
