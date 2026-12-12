use axum::{
    Json,
    extract::{Path, Query, State},
};
use uuid::Uuid;

use super::{model::User, repository};
use crate::{
    auth::AdminUser,
    error::{AppError, AppResult},
    pagination::{CursorParams, Page},
    state::AppState,
};

/// GET /admin/users?limit=50&after=<id>
pub async fn list(
    _admin: AdminUser,
    State(state): State<AppState>,
    Query(params): Query<CursorParams>,
) -> AppResult<Json<Page<User>>> {
    let limit = params.limit();
    // On demande une ligne de plus pour savoir s'il existe une page suivante
    let rows = repository::list(&state.db, params.after, limit + 1).await?;
    Ok(Json(Page::from_rows(rows, limit, |user| user.id)))
}

/// GET /admin/users/{id}
/// Un id qui n'est pas un UUID valide est rejeté par axum avec un 400.
pub async fn get(_admin: AdminUser, State(state): State<AppState>, Path(id): Path<Uuid>) -> AppResult<Json<User>> {
    repository::find_by_id(&state.db, id)
        .await?
        .map(Json)
        .ok_or(AppError::NotFound)
}
