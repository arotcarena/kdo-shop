//! `GET /media/*` : service des fichiers, à monter avec `nest_service("/media", …)`.
//!
//! - Les fichiers existants sont servis par `ServeDir` (lecture asynchrone,
//!   ETag / Last-Modified, réponses 304).
//! - Un résultat de filtre absent (`/media/cache/<filtre>/<file>`) est généré
//!   depuis l'original, enregistré, puis renvoyé : les demandes suivantes
//!   sont servies en statique (≈ LiipImagine).
//! - Seuls les fichiers `.webp` sont servis (pas le compteur `.sequence`, ni
//!   les fichiers temporaires d'une écriture en cours). À élargir à une liste
//!   d'extensions le jour où d'autres types de fichiers seront enregistrés.
//! - `Cache-Control: immutable` sur un an : un fichier n'est jamais modifié
//!   (une nouvelle photo a toujours un nouveau nom).
//!
//! En production, nginx peut servir le dossier directement et ne passer la
//! main ici que pour les fichiers absents (`try_files $uri @api`).

use axum::{
    Router,
    extract::{Request, State},
    http::{
        HeaderValue, StatusCode, Uri,
        header::{CACHE_CONTROL, CONTENT_TYPE},
    },
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use tower_http::{services::ServeDir, set_header::SetResponseHeaderLayer};

use super::{Media, service::EXTENSION};

const IMMUTABLE: HeaderValue = HeaderValue::from_static("public, max-age=31536000, immutable");

pub fn service(media: Media) -> Router {
    let files = ServeDir::new(media.root())
        .append_index_html_on_directories(false)
        .fallback(get(generate_filtered).with_state(media));
    Router::new()
        .fallback_service(files)
        .layer(SetResponseHeaderLayer::overriding(CACHE_CONTROL, cache_control))
        .layer(middleware::from_fn(only_webp))
}

async fn only_webp(request: Request, next: Next) -> Response {
    let is_webp = request.uri().path().rsplit_once('.').is_some_and(|(_, extension)| extension == EXTENSION);
    if is_webp { next.run(request).await } else { StatusCode::NOT_FOUND.into_response() }
}

/// Cache long uniquement sur les fichiers trouvés (une 404 ne doit pas rester en cache)
fn cache_control(response: &Response) -> Option<HeaderValue> {
    (response.status().is_success() || response.status() == StatusCode::NOT_MODIFIED).then_some(IMMUTABLE)
}

/// Fichier absent : si c'est un résultat de filtre, on le génère
async fn generate_filtered(State(media): State<Media>, uri: Uri) -> Response {
    let Some((filter, file)) = uri.path().strip_prefix("/cache/").and_then(|rest| rest.split_once('/')) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match media.filtered(filter, file).await {
        Ok(Some(webp)) => ([(CONTENT_TYPE, "image/webp")], webp).into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(error) => {
            tracing::error!(%error, path = uri.path(), "génération d'une vignette impossible");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
