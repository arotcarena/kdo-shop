use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::types::Json;
use uuid::Uuid;

use crate::{categories::model::CategoryLink, show_content::ShowContent};

/// Prix d'un produit, en centimes.
/// Stocké dans les colonnes `price_*` de la table products (pas de table à
/// part : aucune jointure pour afficher un prix), exposé en objet `price`.
///
/// `discount` et `discountExpiresAt` valent null si la remise a expiré :
/// le calcul est fait en SQL (voir `price_columns!`), le front n'a qu'à
/// afficher ce qu'il reçoit.
#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Price {
    #[sqlx(rename = "price_standard")]
    pub standard: i32,
    #[sqlx(rename = "price_discount")]
    pub discount: Option<i32>,
    #[sqlx(rename = "price_discount_expires_at")]
    pub discount_expires_at: Option<DateTime<Utc>>,
}

/// Produit tel qu'affiché dans une liste (card) : uniquement l'utile.
#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ProductCard {
    pub id: Uuid,
    pub slug: String,
    pub designation: String,
    pub short_description: String,
    #[sqlx(flatten)]
    pub price: Price,
}

/// Page product_show : contenu complet, prix et catégories.
#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Product {
    pub id: Uuid,
    #[sqlx(flatten)]
    #[serde(flatten)]
    pub content: ShowContent,
    #[sqlx(flatten)]
    pub price: Price,
    /// ManyToMany categories, triées par désignation
    pub categories: Json<Vec<CategoryLink>>,
}
