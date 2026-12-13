//! Routes d'administration des photos : toutes protégées par `AdminUser`.
//!
//! Le handler lit le formulaire, demande à `Media` de traiter et d'enregistrer
//! les fichiers (en parallèle), puis enregistre le résultat en base. Si la
//! base refuse, les fichiers déjà écrits sont supprimés.

use axum::{
    Json,
    extract::{Multipart, Path, State, multipart::MultipartError},
    http::StatusCode,
};
use media::{
    Filter, Media, MediaError, Size, Source, Stored, Upload,
    multipart::{self, Form, UploadedFile},
};
use uuid::Uuid;

use super::{
    model::{CategorySlot, NewPicture, PicturesOrder},
    presets,
    repository::{self, ReorderOutcome},
};
use crate::{
    auth::AdminUser,
    categories::{self, model::AdminCategory},
    error::{AppError, AppResult, Violation},
    products::{self, model::AdminProduct},
    state::AppState,
    validation::SHORT_TEXT_MAX,
};

/// Champs des formulaires d'upload
const PRODUCT_FILES_FIELD: &str = "files";
const CATEGORY_FILE_FIELD: &str = "file";
const ALT_FIELD: &str = "alt";

/// POST /admin/products/{id}/pictures (multipart : `files`…, `alt`?) → le produit à jour
pub async fn add_to_product(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    multipart: Multipart,
) -> AppResult<Json<AdminProduct>> {
    let form = read_form(multipart, PRODUCT_FILES_FIELD).await?;
    let alt = read_alt(&form)?;
    let files: Vec<&UploadedFile> = form.files_of(PRODUCT_FILES_FIELD).collect();
    if files.is_empty() {
        return Err(violation(PRODUCT_FILES_FIELD, "Aucun fichier envoyé."));
    }

    let mut directory = repository::product_directory(&state.db, id).await?.ok_or(AppError::NotFound)?;
    if directory.is_empty() {
        directory.push(presets::NO_CATEGORY_DIR.into());
    }

    let stored = store_all(&state.media, &files, &directory, presets::PRODUCT, presets::PRODUCT_FILTERS, PRODUCT_FILES_FIELD).await?;
    let pictures: Vec<NewPicture> =
        files.iter().zip(&stored).map(|(upload, stored)| new_picture(upload, stored, &alt)).collect();
    let saved = repository::add_to_product(&state.db, id, &pictures).await;
    if !matches!(saved, Ok(true)) {
        state.media.remove(stored.into_iter().map(|s| s.file).collect()).await;
    }
    if !saved? {
        return Err(AppError::NotFound);
    }

    let mut conn = state.db.acquire().await?;
    products::repository::admin_find_by_id(&mut conn, id).await?.map(Json).ok_or(AppError::NotFound)
}

/// PUT /admin/products/{id}/pictures/order { pictureIds } → le produit à jour
pub async fn reorder(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(order): Json<PicturesOrder>,
) -> AppResult<Json<AdminProduct>> {
    match repository::reorder(&state.db, id, &order.picture_ids).await? {
        ReorderOutcome::Done => {}
        ReorderOutcome::NotFound => return Err(AppError::NotFound),
        ReorderOutcome::Invalid => {
            return Err(violation("pictureIds", "La liste doit contenir toutes les photos du produit, une fois chacune."));
        }
    }
    let mut conn = state.db.acquire().await?;
    products::repository::admin_find_by_id(&mut conn, id).await?.map(Json).ok_or(AppError::NotFound)
}

/// PUT /admin/categories/{id}/pictures/{small|large} (multipart : `file`, `alt`?) → la catégorie à jour
pub async fn set_category_picture(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path((id, slot)): Path<(Uuid, CategorySlot)>,
    multipart: Multipart,
) -> AppResult<Json<AdminCategory>> {
    let form = read_form(multipart, CATEGORY_FILE_FIELD).await?;
    let alt = read_alt(&form)?;
    let Some(file) = form.files_of(CATEGORY_FILE_FIELD).next() else {
        return Err(violation(CATEGORY_FILE_FIELD, "Aucun fichier envoyé."));
    };

    let directory = repository::category_directory(&state.db, id).await?.ok_or(AppError::NotFound)?;
    let mut stored = store_all(&state.media, &[file], &directory, slot.size(), &[], CATEGORY_FILE_FIELD).await?;
    let stored = stored.remove(0);

    let saved = repository::set_category_picture(&state.db, id, slot, &new_picture(file, &stored, &alt)).await;
    match &saved {
        Ok(Some(old_file)) => state.media.remove(old_file.iter().cloned().collect()).await,
        Ok(None) | Err(_) => state.media.remove(vec![stored.file.clone()]).await,
    }
    if saved?.is_none() {
        return Err(AppError::NotFound);
    }

    let mut conn = state.db.acquire().await?;
    categories::repository::admin_find_by_id(&mut conn, id).await?.map(Json).ok_or(AppError::NotFound)
}

/// DELETE /admin/pictures/{id} → 204
pub async fn delete(_admin: AdminUser, State(state): State<AppState>, Path(id): Path<Uuid>) -> AppResult<StatusCode> {
    let file = repository::delete(&state.db, id).await?.ok_or(AppError::NotFound)?;
    state.media.remove(vec![file]).await;
    Ok(StatusCode::NO_CONTENT)
}

// --- Outils ---------------------------------------------------------------------

fn violation(field: &'static str, message: impl Into<String>) -> AppError {
    AppError::Validation(vec![Violation::new(field, message)])
}

async fn read_form(multipart: Multipart, field: &'static str) -> AppResult<Form> {
    let form = multipart::read(multipart).await.map_err(|error: MultipartError| {
        if error.status() == StatusCode::PAYLOAD_TOO_LARGE {
            violation(field, "Envoi trop volumineux.")
        } else {
            violation(field, "Envoi illisible. Veuillez réessayer.")
        }
    })?;
    let max_mb = presets::MAX_UPLOAD_BYTES / 1024 / 1024;
    if let Some(file) = form.files.iter().find(|file| file.bytes.len() > presets::MAX_UPLOAD_BYTES) {
        return Err(violation(field, format!("« {} » dépasse {max_mb} Mo.", file.name)));
    }
    Ok(form)
}

fn read_alt(form: &Form) -> AppResult<String> {
    let alt = form.texts.get(ALT_FIELD).map(|alt| alt.trim().to_owned()).unwrap_or_default();
    if alt.chars().count() > SHORT_TEXT_MAX {
        return Err(violation(ALT_FIELD, format!("{SHORT_TEXT_MAX} caractères maximum.")));
    }
    Ok(alt)
}

/// Traite et enregistre les fichiers en parallèle (chacun sur un cœur, dans la
/// limite du pool de `Media`). Tout ou rien : si un fichier est refusé, ceux
/// déjà enregistrés sont supprimés.
async fn store_all(
    media: &Media,
    files: &[&UploadedFile],
    directory: &[String],
    size: Size,
    filters: &'static [Filter],
    field: &'static str,
) -> AppResult<Vec<Stored>> {
    let tasks: Vec<_> = files
        .iter()
        .map(|file| {
            let media = media.clone();
            let upload = Upload {
                source: Source::Bytes(file.bytes.clone()),
                original_name: file.name.clone(),
                directory: directory.to_vec(),
                size,
                filters,
            };
            tokio::spawn(async move { media.store(upload).await })
        })
        .collect();

    let mut stored = Vec::with_capacity(files.len());
    let mut first_error = None;
    for (task, file) in tasks.into_iter().zip(files) {
        match task.await {
            Ok(Ok(result)) => stored.push(result),
            Ok(Err(error)) => {
                first_error.get_or_insert((file.name.clone(), error));
            }
            Err(join_error) => {
                first_error.get_or_insert((file.name.clone(), MediaError::Io(std::io::Error::other(join_error))));
            }
        }
    }
    let Some((name, error)) = first_error else {
        return Ok(stored);
    };

    media.remove(stored.into_iter().map(|s| s.file).collect()).await;
    if error.is_client_error() {
        let reason = match error {
            MediaError::UnsupportedFormat => "n'est pas une image JPEG, PNG ou WebP.",
            MediaError::TooLarge => "est trop grande (12 000 px de côté au maximum).",
            _ => "est illisible ou endommagée.",
        };
        Err(violation(field, format!("« {name} » {reason}")))
    } else {
        tracing::error!(%error, name, "traitement d'une photo impossible");
        Err(AppError::Internal("traitement d'une photo"))
    }
}

fn new_picture(upload: &UploadedFile, stored: &Stored, alt: &str) -> NewPicture {
    NewPicture {
        name: upload.name.chars().take(SHORT_TEXT_MAX).collect(),
        alt: alt.to_owned(),
        file: stored.file.clone(),
        size: stored.size as i32,
    }
}
