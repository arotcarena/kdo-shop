use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

/// Utilisateur tel qu'exposé par l'API.
/// Volontairement SANS password_hash : ce champ ne doit jamais sortir de la base.
#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: Uuid,
    /// Identifiant de connexion, unique (sans tenir compte de la casse)
    pub email: String,
    /// Rôles à la Symfony : "ROLE_ADMIN"…
    pub roles: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Ce qu'il faut pour vérifier une connexion. Uniquement utilisé par le login,
/// jamais sérialisé.
#[derive(sqlx::FromRow)]
pub struct Credentials {
    pub id: Uuid,
    pub email: String,
    pub roles: Vec<String>,
    pub password_hash: String,
}
