//! Module products : liste des produits d'une catégorie et page product_show.

mod handlers;
mod model;
mod repository;

use axum::{Router, routing::get};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/categories/{slug}/products", get(handlers::list_by_category))
        .route("/products/{slug}", get(handlers::get))
}
