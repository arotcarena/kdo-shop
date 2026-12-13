//! Module products : liste des produits d'une catégorie, page product_show,
//! et administration des produits.

mod admin_handlers;
mod handlers;
pub mod model;
pub mod repository;

use axum::{Router, routing::get};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/categories/{slug}/products", get(handlers::list_by_category))
        .route("/products/{slug}", get(handlers::get))
        // Admin
        .route("/admin/products", get(admin_handlers::list).post(admin_handlers::create))
        .route(
            "/admin/products/{id}",
            get(admin_handlers::get).patch(admin_handlers::update).delete(admin_handlers::delete),
        )
}
