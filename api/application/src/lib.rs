//! La lib `api` : tout le code de l'API.
//!
//! Le serveur (`src/main.rs`) et les autres binaires (`src/bin/` : fixtures,
//! imports…) l'utilisent : un import automatisé passe par exactement le même
//! code que l'admin (traitement des photos, SQL…).

pub mod app;
mod auth;
mod categories;
pub mod config;
mod error;
mod http;
mod pagination;
pub mod pictures;
mod products;
mod purchases;
mod shipping;
mod show_content;
mod state;
mod users;
mod validation;
