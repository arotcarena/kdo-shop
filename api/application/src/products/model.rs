use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use uuid::Uuid;

use crate::{
    categories::model::CategoryLink,
    pictures::model::{AdminPicture, PictureRef},
    show_content::ShowContent,
    validation::nullable,
};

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
    /// Photo en position 1 (null si le produit n'en a pas)
    pub picture: Option<Json<PictureRef>>,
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
    /// Photos, triées par position
    pub pictures: Json<Vec<PictureRef>>,
}

// --- Admin --------------------------------------------------------------------

/// Produit dans la liste de l'admin. Prix brut : la remise telle qu'enregistrée,
/// même expirée (l'admin doit voir ce qui est en base).
#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AdminProductListItem {
    pub id: Uuid,
    pub slug: String,
    pub designation: String,
    #[sqlx(flatten)]
    pub price: Price,
    /// Photo en position 1, pour la vignette
    pub picture: Option<Json<PictureRef>>,
    pub updated_at: DateTime<Utc>,
}

/// Produit dans le formulaire d'édition de l'admin.
#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AdminProduct {
    pub id: Uuid,
    #[sqlx(flatten)]
    #[serde(flatten)]
    pub content: ShowContent,
    #[sqlx(flatten)]
    pub price: Price,
    /// Catégories choisies dans l'admin (liens directs uniquement, pas les
    /// ancêtres ajoutés automatiquement)
    pub category_ids: Vec<Uuid>,
    /// Photos, triées par position
    pub pictures: Json<Vec<AdminPicture>>,
}

/// POST /admin/products : on crée avec la seule désignation, le reste se
/// remplit ensuite sur la page d'édition.
#[derive(Deserialize)]
pub struct NewProduct {
    pub designation: String,
}

/// PATCH /admin/products/{id} : uniquement les champs envoyés sont modifiés
/// (l'admin enregistre champ par champ, à la sortie du champ).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProductPatch {
    pub slug: Option<String>,
    pub designation: Option<String>,
    pub short_description: Option<String>,
    pub long_description: Option<String>,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    pub price_standard: Option<i32>,
    /// `null` pour retirer la remise
    #[serde(default, deserialize_with = "nullable")]
    pub price_discount: Option<Option<i32>>,
    /// `null` pour une remise sans date de fin
    #[serde(default, deserialize_with = "nullable")]
    pub price_discount_expires_at: Option<Option<DateTime<Utc>>>,
    /// Remplace la liste des catégories (liens directs)
    pub category_ids: Option<Vec<Uuid>>,
}

impl ProductPatch {
    pub fn has_column_changes(&self) -> bool {
        self.slug.is_some()
            || self.designation.is_some()
            || self.short_description.is_some()
            || self.long_description.is_some()
            || self.meta_title.is_some()
            || self.meta_description.is_some()
            || self.price_standard.is_some()
            || self.price_discount.is_some()
            || self.price_discount_expires_at.is_some()
    }
}
