//! Module users : modèle, accès base (repository) et handlers HTTP.
//! Toutes les routes sont réservées aux administrateurs (données personnelles).

mod handlers;
mod model;
pub mod repository;

use axum::{Router, routing::get};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/admin/users", get(handlers::list))
        .route("/admin/users/{id}", get(handlers::get))
}
