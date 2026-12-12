//! Accès à la table users. Toutes les requêtes SQL du module sont ici.
//! On liste explicitement les colonnes (pas de SELECT *) : on ne charge que
//! l'utile, et password_hash n'est lu que par `find_credentials_by_email`.

use sqlx::PgPool;
use uuid::Uuid;

use super::model::{Credentials, User};

/// Page d'utilisateurs triés par id (UUID v7 → ordre de création).
/// Pagination par curseur : `WHERE id > $after` utilise directement l'index de
/// la clé primaire, quel que soit le nombre de lignes (contrairement à OFFSET).
/// Deux requêtes distinctes plutôt qu'un `$1 IS NULL OR id > $1`, pour que
/// Postgres ait toujours un plan simple et optimal.
pub async fn list(db: &PgPool, after: Option<Uuid>, limit: i64) -> sqlx::Result<Vec<User>> {
    match after {
        Some(after) => {
            sqlx::query_as::<_, User>(
                "SELECT id, email, roles, created_at, updated_at
                 FROM users
                 WHERE id > $1
                 ORDER BY id
                 LIMIT $2",
            )
            .bind(after)
            .bind(limit)
            .fetch_all(db)
            .await
        }
        None => {
            sqlx::query_as::<_, User>(
                "SELECT id, email, roles, created_at, updated_at
                 FROM users
                 ORDER BY id
                 LIMIT $1",
            )
            .bind(limit)
            .fetch_all(db)
            .await
        }
    }
}

pub async fn find_by_id(db: &PgPool, id: Uuid) -> sqlx::Result<Option<User>> {
    sqlx::query_as::<_, User>(
        "SELECT id, email, roles, created_at, updated_at
         FROM users
         WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

/// Pour le login. `lower(email) = lower($1)` utilise l'index unique
/// `users_email_unique`.
pub async fn find_credentials_by_email(db: &PgPool, email: &str) -> sqlx::Result<Option<Credentials>> {
    sqlx::query_as::<_, Credentials>(
        "SELECT id, email, roles, password_hash
         FROM users
         WHERE lower(email) = lower($1)",
    )
    .bind(email)
    .fetch_optional(db)
    .await
}
