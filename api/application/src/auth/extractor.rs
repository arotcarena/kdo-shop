//! Extracteur `AdminUser` : à mettre en paramètre d'un handler pour le
//! réserver aux administrateurs (≈ `#[IsGranted('ROLE_ADMIN')]` de Symfony).
//!
//! ```ignore
//! pub async fn update(_admin: AdminUser, ...) -> AppResult<...>
//! ```
//!
//! Lit `Authorization: Bearer <token>`, vérifie la signature et l'expiration
//! (en mémoire, sans requête SQL), puis le rôle ROLE_ADMIN.
//! Pas de token / token invalide → 401 ; connecté sans le rôle → 403.

use axum::{extract::FromRequestParts, http::header::AUTHORIZATION, http::request::Parts};

use super::jwt::Claims;
use crate::{error::AppError, state::AppState};

pub const ROLE_ADMIN: &str = "ROLE_ADMIN";

pub struct AdminUser(
    // Pas encore lu par les handlers, mais disponible (id, email…)
    #[allow(dead_code)] pub Claims,
);

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .ok_or(AppError::Unauthorized)?;

        let claims = state.jwt.verify(token)?;
        if !claims.has_role(ROLE_ADMIN) {
            return Err(AppError::Forbidden);
        }
        Ok(AdminUser(claims))
    }
}
