//! Module categories : arbre des catégories (menu) et page category_show.
//! La liste des produits d'une catégorie est dans le module products.

mod handlers;
pub mod model;
mod repository;

use axum::{Router, routing::get};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/categories", get(handlers::list))
        .route("/categories/{slug}", get(handlers::get))
}
