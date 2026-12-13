use axum::{
    Json,
    extract::{Path, Query, State},
};

use super::{
    model::{Product, ProductCard},
    repository,
};
use crate::{
    error::{AppError, AppResult},
    pagination::{CursorParams, Page},
    state::AppState,
};

/// GET /categories/{slug}/products?limit=50&after=<id>
pub async fn list_by_category(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(params): Query<CursorParams>,
) -> AppResult<Json<Page<ProductCard>>> {
    let limit = params.limit();
    // Une ligne de plus pour savoir s'il existe une page suivante
    let rows = repository::list_by_category(&state.db, &slug, params.after, limit + 1).await?;
    Ok(Json(Page::from_rows(rows, limit, |product| product.id)))
}

/// GET /products/{slug}
pub async fn get(State(state): State<AppState>, Path(slug): Path<String>) -> AppResult<Json<Product>> {
    repository::find_by_slug(&state.db, &slug)
        .await?
        .map(Json)
        .ok_or(AppError::NotFound)
}
