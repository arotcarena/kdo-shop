use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use serde_json::json;

/// Erreur commune à tous les handlers : convertie automatiquement en réponse HTTP JSON.
#[derive(Debug)]
pub enum AppError {
    /// 401 : pas de token, token invalide ou expiré, identifiants incorrects
    Unauthorized,
    /// 403 : connecté, mais sans le rôle requis
    Forbidden,
    NotFound,
    /// 409 : l'opération est impossible dans l'état actuel (ex. : supprimer une
    /// catégorie qui a des sous-catégories)
    Conflict(&'static str),
    /// 422 : données invalides, avec le détail par champ
    Validation(Vec<Violation>),
    Database(sqlx::Error),
    /// Erreur interne hors base (hash du mot de passe, signature du token…)
    Internal(&'static str),
}

/// Une erreur de validation sur un champ (nom du champ en camelCase, comme le JSON)
#[derive(Debug, Serialize)]
pub struct Violation {
    pub field: &'static str,
    pub message: String,
}

impl Violation {
    pub fn new(field: &'static str, message: impl Into<String>) -> Self {
        Self { field, message: message.into() }
    }
}

pub type AppResult<T> = Result<T, AppError>;

// Permet d'utiliser `?` sur les appels sqlx dans les handlers
impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        AppError::Database(error)
    }
}

/// Code d'erreur Postgres d'une erreur sqlx ("23505" : unicité, "23503" : clé
/// étrangère…), pour transformer une contrainte violée en réponse précise.
pub fn pg_error_code(error: &sqlx::Error) -> Option<String> {
    error.as_database_error()?.code().map(|code| code.into_owned())
}

pub const UNIQUE_VIOLATION: &str = "23505";
pub const FOREIGN_KEY_VIOLATION: &str = "23503";
/// Suppression bloquée par un `ON DELETE RESTRICT`
pub const RESTRICT_VIOLATION: &str = "23001";

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Authentification requise"),
            AppError::Forbidden => (StatusCode::FORBIDDEN, "Accès refusé"),
            AppError::NotFound => (StatusCode::NOT_FOUND, "Ressource introuvable"),
            AppError::Conflict(message) => (StatusCode::CONFLICT, message),
            AppError::Validation(violations) => {
                let body = json!({ "error": "Données invalides", "violations": violations });
                return (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response();
            }
            AppError::Database(error) => {
                // Le détail est loggé côté serveur, jamais renvoyé au client
                tracing::error!(%error, "erreur base de données");
                (StatusCode::INTERNAL_SERVER_ERROR, "Erreur interne")
            }
            AppError::Internal(context) => {
                tracing::error!(context, "erreur interne");
                (StatusCode::INTERNAL_SERVER_ERROR, "Erreur interne")
            }
        };

        (status, Json(json!({ "error": message }))).into_response()
    }
}

#[cfg(test)]
mod tests {
    use http_body_util::BodyExt;
    use serde_json::Value;

    use super::*;

    async fn response(error: AppError) -> (StatusCode, Value) {
        let response = error.into_response();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    #[tokio::test]
    async fn each_error_has_its_status_and_a_json_message() {
        let cases = [
            (AppError::Unauthorized, StatusCode::UNAUTHORIZED, "Authentification requise"),
            (AppError::Forbidden, StatusCode::FORBIDDEN, "Accès refusé"),
            (AppError::NotFound, StatusCode::NOT_FOUND, "Ressource introuvable"),
            (AppError::Conflict("Impossible ici"), StatusCode::CONFLICT, "Impossible ici"),
        ];
        for (error, status, message) in cases {
            assert_eq!(response(error).await, (status, json!({ "error": message })));
        }
    }

    #[tokio::test]
    async fn validation_lists_the_violations() {
        let (status, body) = response(AppError::Validation(vec![Violation::new("slug", "Ce slug est déjà utilisé.")])).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            body,
            json!({ "error": "Données invalides", "violations": [{ "field": "slug", "message": "Ce slug est déjà utilisé." }] })
        );
    }

    #[tokio::test]
    async fn internal_details_are_never_sent_to_the_client() {
        let (status, body) = response(AppError::Database(sqlx::Error::Protocol("détail secret".into()))).await;
        assert_eq!((status, body), (StatusCode::INTERNAL_SERVER_ERROR, json!({ "error": "Erreur interne" })));
        let (status, body) = response(AppError::Internal("signature du token")).await;
        assert_eq!((status, body), (StatusCode::INTERNAL_SERVER_ERROR, json!({ "error": "Erreur interne" })));
    }

    #[test]
    fn sqlx_errors_convert_and_only_database_errors_have_a_code() {
        assert!(matches!(AppError::from(sqlx::Error::RowNotFound), AppError::Database(_)));
        assert_eq!(pg_error_code(&sqlx::Error::RowNotFound), None);
    }
}
