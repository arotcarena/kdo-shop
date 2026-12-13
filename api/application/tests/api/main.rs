//! Tests d'intégration et fonctionnels de l'API : `cargo test --test api`.
//!
//! - Chaque test reçoit sa **propre base PostgreSQL**, créée par
//!   `#[sqlx::test]` (migrations appliquées) sur le serveur de test
//!   (`DATABASE_URL`), puis supprimée. Les tests sont indépendants et
//!   tournent en parallèle.
//! - L'API complète (`api::app::router`) est appelée **en mémoire** (tower
//!   `oneshot`) : pas de serveur HTTP, pas de port.
//! - Les fichiers (photos) vont dans un dossier temporaire propre au test,
//!   supprimé à la fin.
//! - On teste des comportements observables (statuts, JSON, fichiers
//!   servis), pas les détails internes.
//!
//! Un seul binaire de test (ce fichier + ses modules) : compilé et lié une
//! seule fois, quel que soit le nombre de fichiers de tests.

mod support;

mod auth;
mod categories;
mod pictures;
mod products;
mod users;
