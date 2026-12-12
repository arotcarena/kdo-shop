//! Champs communs aux entités "affichables" (produits, catégories) :
//! l'équivalent du `ShowContentTrait` Symfony.
//!
//! Rust n'a pas d'héritage de champs : on compose. Chaque entité embarque un
//! `ShowContent` avec `#[sqlx(flatten)]` (lu depuis les colonnes de la même
//! ligne SQL) et `#[serde(flatten)]` (les champs sortent au premier niveau du
//! JSON, comme si la struct les déclarait elle-même).

use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ShowContent {
    pub slug: String,
    pub designation: String,
    pub short_description: String,
    pub long_description: String,
    pub meta_title: String,
    pub meta_description: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Colonnes SQL de `ShowContent`, préfixées par l'alias de table `$alias`.
/// Utilisable dans `concat!` pour écrire les requêtes sans répéter la liste.
#[macro_export]
macro_rules! show_content_columns {
    ($alias:literal) => {
        concat!(
            $alias, ".slug, ",
            $alias, ".designation, ",
            $alias, ".short_description, ",
            $alias, ".long_description, ",
            $alias, ".meta_title, ",
            $alias, ".meta_description, ",
            $alias, ".created_at, ",
            $alias, ".updated_at"
        )
    };
}
