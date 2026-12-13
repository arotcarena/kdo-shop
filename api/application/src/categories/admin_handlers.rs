//! Routes d'administration des catégories : toutes protégées par `AdminUser`.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    model::{AdminCategory, AdminCategoryListItem, CategoryPatch, NewCategory},
    repository::{self, UpdateOutcome},
};
use crate::{
    auth::AdminUser,
    error::{AppError, AppResult, FOREIGN_KEY_VIOLATION, RESTRICT_VIOLATION, UNIQUE_VIOLATION, Violation, pg_error_code},
    http::Created,
    pagination::{NumberedPage, PageParams},
    state::AppState,
    validation::{LONG_TEXT_MAX, SHORT_TEXT_MAX, Violations},
};

/// GET /admin/categories?page=1&itemsPerPage=20&search=…
/// (pour les listes déroulantes, l'arbre complet est donné par GET /categories)
pub async fn list(
    _admin: AdminUser,
    State(state): State<AppState>,
    Query(params): Query<PageParams>,
) -> AppResult<Json<NumberedPage<AdminCategoryListItem>>> {
    let search = params.search_pattern();
    let (items, total_items) =
        repository::admin_list(&state.db, search.as_deref(), params.limit(), params.offset()).await?;
    Ok(Json(NumberedPage { items, total_items }))
}

/// GET /admin/categories/{id}
pub async fn get(_admin: AdminUser, State(state): State<AppState>, Path(id): Path<Uuid>) -> AppResult<Json<AdminCategory>> {
    let mut conn = state.db.acquire().await?;
    repository::admin_find_by_id(&mut conn, id)
        .await?
        .map(Json)
        .ok_or(AppError::NotFound)
}

/// POST /admin/categories { designation, parentId? } → 201 { id }
pub async fn create(
    _admin: AdminUser,
    State(state): State<AppState>,
    Json(payload): Json<NewCategory>,
) -> AppResult<(StatusCode, Json<Created>)> {
    let designation = payload.designation.trim();
    let mut violations = Violations::default();
    violations.required("designation", Some(designation), SHORT_TEXT_MAX);
    violations.into_result()?;

    match repository::admin_create(&state.db, designation, payload.parent_id).await {
        Ok(id) => Ok((StatusCode::CREATED, Json(Created { id }))),
        Err(error) if pg_error_code(&error).as_deref() == Some(FOREIGN_KEY_VIOLATION) => {
            Err(AppError::Validation(vec![Violation::new("parentId", "Catégorie parente introuvable.")]))
        }
        Err(error) => Err(error.into()),
    }
}

/// PATCH /admin/categories/{id} → la catégorie à jour
pub async fn update(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(mut patch): Json<CategoryPatch>,
) -> AppResult<Json<AdminCategory>> {
    for value in [&mut patch.slug, &mut patch.designation, &mut patch.meta_title] {
        if let Some(v) = value {
            *v = v.trim().to_owned();
        }
    }
    let mut violations = Violations::default();
    violations.slug("slug", patch.slug.as_deref());
    violations.required("designation", patch.designation.as_deref(), SHORT_TEXT_MAX);
    violations.max_len("shortDescription", patch.short_description.as_deref(), LONG_TEXT_MAX);
    violations.max_len("longDescription", patch.long_description.as_deref(), LONG_TEXT_MAX);
    violations.max_len("metaTitle", patch.meta_title.as_deref(), SHORT_TEXT_MAX);
    violations.max_len("metaDescription", patch.meta_description.as_deref(), LONG_TEXT_MAX);
    violations.into_result()?;

    match repository::admin_update(&state.db, id, &patch).await {
        Ok(UpdateOutcome::Updated(category)) => Ok(Json(category)),
        Ok(UpdateOutcome::NotFound) => Err(AppError::NotFound),
        Ok(UpdateOutcome::ParentCycle) => Err(AppError::Validation(vec![Violation::new(
            "parentId",
            "Une catégorie ne peut pas être rangée dans elle-même ni dans une de ses sous-catégories.",
        )])),
        Err(error) => Err(match pg_error_code(&error).as_deref() {
            Some(UNIQUE_VIOLATION) => AppError::Validation(vec![Violation::new("slug", "Ce slug est déjà utilisé.")]),
            Some(FOREIGN_KEY_VIOLATION) => {
                AppError::Validation(vec![Violation::new("parentId", "Catégorie parente introuvable.")])
            }
            _ => error.into(),
        }),
    }
}

/// DELETE /admin/categories/{id} → 204 ; 409 si elle a des sous-catégories
pub async fn delete(_admin: AdminUser, State(state): State<AppState>, Path(id): Path<Uuid>) -> AppResult<StatusCode> {
    match repository::admin_delete(&state.db, id).await {
        Ok(Some(files)) => {
            state.media.remove(files).await;
            Ok(StatusCode::NO_CONTENT)
        }
        Ok(None) => Err(AppError::NotFound),
        Err(error) if pg_error_code(&error).as_deref() == Some(RESTRICT_VIOLATION) => Err(AppError::Conflict(
            "Cette catégorie a des sous-catégories : supprimez-les ou déplacez-les d'abord.",
        )),
        Err(error) => Err(error.into()),
    }
}
