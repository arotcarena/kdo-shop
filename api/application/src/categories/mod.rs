//! Module categories : arbre des catégories (menu), page category_show, et
//! administration des catégories.
//! La liste des produits d'une catégorie est dans le module products.

mod admin_handlers;
mod handlers;
pub mod model;
pub mod repository;

use axum::{Router, routing::get};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/categories", get(handlers::list))
        .route("/categories/{slug}", get(handlers::get))
        // Admin
        .route("/admin/categories", get(admin_handlers::list).post(admin_handlers::create))
        .route(
            "/admin/categories/{id}",
            get(admin_handlers::get).patch(admin_handlers::update).delete(admin_handlers::delete),
        )
}
