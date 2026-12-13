//! Routes d'administration des produits : toutes protégées par `AdminUser`.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    model::{AdminProduct, AdminProductListItem, NewProduct, ProductPatch},
    repository,
};
use crate::{
    auth::AdminUser,
    error::{AppError, AppResult, FOREIGN_KEY_VIOLATION, UNIQUE_VIOLATION, Violation, pg_error_code},
    http::Created,
    pagination::{NumberedPage, PageParams},
    state::AppState,
    validation::{LONG_TEXT_MAX, SHORT_TEXT_MAX, Violations},
};

/// GET /admin/products?page=1&itemsPerPage=20&search=…
pub async fn list(
    _admin: AdminUser,
    State(state): State<AppState>,
    Query(params): Query<PageParams>,
) -> AppResult<Json<NumberedPage<AdminProductListItem>>> {
    let search = params.search_pattern();
    let (items, total_items) =
        repository::admin_list(&state.db, search.as_deref(), params.limit(), params.offset()).await?;
    Ok(Json(NumberedPage { items, total_items }))
}

/// GET /admin/products/{id}
pub async fn get(_admin: AdminUser, State(state): State<AppState>, Path(id): Path<Uuid>) -> AppResult<Json<AdminProduct>> {
    let mut conn = state.db.acquire().await?;
    repository::admin_find_by_id(&mut conn, id)
        .await?
        .map(Json)
        .ok_or(AppError::NotFound)
}

/// POST /admin/products { designation } → 201 { id }
pub async fn create(
    _admin: AdminUser,
    State(state): State<AppState>,
    Json(payload): Json<NewProduct>,
) -> AppResult<(StatusCode, Json<Created>)> {
    let designation = payload.designation.trim();
    let mut violations = Violations::default();
    violations.required("designation", Some(designation), SHORT_TEXT_MAX);
    violations.into_result()?;

    let id = repository::admin_create(&state.db, designation).await?;
    Ok((StatusCode::CREATED, Json(Created { id })))
}

/// PATCH /admin/products/{id} → le produit à jour
pub async fn update(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(mut patch): Json<ProductPatch>,
) -> AppResult<Json<AdminProduct>> {
    trim(&mut patch.slug);
    trim(&mut patch.designation);
    trim(&mut patch.meta_title);
    validate(&patch)?;

    match repository::admin_update(&state.db, id, &patch).await {
        Ok(Some(product)) => Ok(Json(product)),
        Ok(None) => Err(AppError::NotFound),
        Err(error) => Err(match pg_error_code(&error).as_deref() {
            Some(UNIQUE_VIOLATION) => AppError::Validation(vec![Violation::new("slug", "Ce slug est déjà utilisé.")]),
            Some(FOREIGN_KEY_VIOLATION) => {
                AppError::Validation(vec![Violation::new("categoryIds", "Catégorie introuvable.")])
            }
            _ => error.into(),
        }),
    }
}

/// DELETE /admin/products/{id} → 204
pub async fn delete(_admin: AdminUser, State(state): State<AppState>, Path(id): Path<Uuid>) -> AppResult<StatusCode> {
    let files = repository::admin_delete(&state.db, id).await?.ok_or(AppError::NotFound)?;
    state.media.remove(files).await;
    Ok(StatusCode::NO_CONTENT)
}

fn trim(value: &mut Option<String>) {
    if let Some(v) = value {
        *v = v.trim().to_owned();
    }
}

fn validate(patch: &ProductPatch) -> AppResult<()> {
    let mut violations = Violations::default();
    violations.slug("slug", patch.slug.as_deref());
    violations.required("designation", patch.designation.as_deref(), SHORT_TEXT_MAX);
    violations.max_len("shortDescription", patch.short_description.as_deref(), LONG_TEXT_MAX);
    violations.max_len("longDescription", patch.long_description.as_deref(), LONG_TEXT_MAX);
    violations.max_len("metaTitle", patch.meta_title.as_deref(), SHORT_TEXT_MAX);
    violations.max_len("metaDescription", patch.meta_description.as_deref(), LONG_TEXT_MAX);
    if patch.price_standard.is_some_and(|price| price < 0) {
        violations.add("priceStandard", "Le prix doit être positif.");
    }
    if patch.price_discount.flatten().is_some_and(|price| price < 0) {
        violations.add("priceDiscount", "Le prix doit être positif.");
    }
    violations.into_result()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn violations(json: &str) -> Vec<(&'static str, String)> {
        let patch: ProductPatch = serde_json::from_str(json).unwrap();
        match validate(&patch) {
            Ok(()) => vec![],
            Err(AppError::Validation(violations)) => violations.into_iter().map(|v| (v.field, v.message)).collect(),
            Err(_) => panic!("erreur inattendue"),
        }
    }

    #[test]
    fn a_valid_patch_passes() {
        assert!(violations("{}").is_empty());
        assert!(
            violations(r#"{"slug": "bougie-2", "designation": "Bougie", "priceStandard": 0, "priceDiscount": null}"#)
                .is_empty()
        );
    }

    #[test]
    fn every_invalid_field_is_reported() {
        let long = "a".repeat(SHORT_TEXT_MAX + 1);
        let json = format!(
            r#"{{"slug": "Pas Valide", "designation": "", "metaTitle": "{long}", "priceStandard": -1, "priceDiscount": -5}}"#
        );
        let fields: Vec<&str> = violations(&json).iter().map(|(field, _)| *field).collect();
        assert_eq!(fields, ["slug", "designation", "metaTitle", "priceStandard", "priceDiscount"]);
    }

    #[test]
    fn long_texts_are_bounded() {
        let json = format!(r#"{{"longDescription": "{}"}}"#, "a".repeat(LONG_TEXT_MAX + 1));
        assert_eq!(violations(&json), [("longDescription", format!("{LONG_TEXT_MAX} caractères maximum."))]);
    }

    #[test]
    fn trim_only_touches_sent_values() {
        let mut value = Some("  Bougie  ".to_owned());
        trim(&mut value);
        assert_eq!(value.as_deref(), Some("Bougie"));
        let mut absent = None;
        trim(&mut absent);
        assert_eq!(absent, None);
    }
}
