use axum::{
    Json,
    extract::{Path, State},
};

use super::{
    model::{Category, CategoryMenuItem},
    repository,
};
use crate::{
    error::{AppError, AppResult},
    state::AppState,
};

/// GET /categories : toutes les catégories à plat, pour le menu
pub async fn list(State(state): State<AppState>) -> AppResult<Json<Vec<CategoryMenuItem>>> {
    Ok(Json(repository::list_for_menu(&state.db).await?))
}

/// GET /categories/{slug}
pub async fn get(State(state): State<AppState>, Path(slug): Path<String>) -> AppResult<Json<Category>> {
    repository::find_by_slug(&state.db, &slug)
        .await?
        .map(Json)
        .ok_or(AppError::NotFound)
}
