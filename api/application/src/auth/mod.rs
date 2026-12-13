//! Authentification : connexion par email + mot de passe, token JWT, et
//! extracteur `AdminUser` pour protéger les routes d'administration.

mod extractor;
mod handlers;
pub mod jwt;
pub mod password;

use axum::{Router, routing::post};

pub use extractor::AdminUser;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/auth/login", post(handlers::login))
}
