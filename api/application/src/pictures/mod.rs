//! Module pictures : photos des produits et des catégories.
//!
//! Le métier uniquement (formats, filtres, dossier d'une photo, SQL, routes
//! de l'admin). Le traitement et le stockage des fichiers sont dans
//! la crate `media` (crates/media), qui ne connaît ni les produits ni les catégories.

mod admin_handlers;
pub mod model;
pub mod presets;
pub mod repository;

use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{delete, post, put},
};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/admin/products/{id}/pictures",
            post(admin_handlers::add_to_product).layer(DefaultBodyLimit::max(presets::MAX_REQUEST_BYTES)),
        )
        .route("/admin/products/{id}/pictures/order", put(admin_handlers::reorder))
        .route(
            "/admin/categories/{id}/pictures/{slot}",
            put(admin_handlers::set_category_picture).layer(DefaultBodyLimit::max(presets::MAX_UPLOAD_BYTES + 64 * 1024)),
        )
        .route("/admin/pictures/{id}", delete(admin_handlers::delete))
}
