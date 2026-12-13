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

#[cfg(test)]
mod tests {
    use super::*;

    fn patch(json: &str) -> ProductPatch {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn patch_reads_only_the_fields_sent() {
        let p = patch(r#"{"designation": "Bougie", "priceStandard": 1290}"#);
        assert_eq!(p.designation.as_deref(), Some("Bougie"));
        assert_eq!(p.price_standard, Some(1290));
        assert!(p.slug.is_none() && p.category_ids.is_none() && p.price_discount.is_none());
    }

    #[test]
    fn patch_distinguishes_a_removed_discount_from_an_untouched_one() {
        assert_eq!(patch("{}").price_discount, None);
        assert_eq!(patch(r#"{"priceDiscount": null}"#).price_discount, Some(None));
        assert_eq!(patch(r#"{"priceDiscount": 990}"#).price_discount, Some(Some(990)));
        assert_eq!(patch(r#"{"priceDiscountExpiresAt": null}"#).price_discount_expires_at, Some(None));
        let date = patch(r#"{"priceDiscountExpiresAt": "2030-01-01T00:00:00Z"}"#).price_discount_expires_at;
        assert_eq!(date.flatten().map(|d| d.to_rfc3339()).as_deref(), Some("2030-01-01T00:00:00+00:00"));
    }

    #[test]
    fn patch_refuses_unknown_fields() {
        // Une faute de frappe dans le front ne doit pas passer inaperçue
        assert!(serde_json::from_str::<ProductPatch>(r#"{"designaton": "x"}"#).is_err());
        assert!(serde_json::from_str::<ProductPatch>(r#"{"id": "x"}"#).is_err());
    }

    #[test]
    fn column_changes_exclude_categories() {
        assert!(!patch("{}").has_column_changes());
        // Les catégories sont dans une autre table
        assert!(!patch(r#"{"categoryIds": []}"#).has_column_changes());
        for json in [
            r#"{"slug": "a"}"#,
            r#"{"designation": "a"}"#,
            r#"{"shortDescription": ""}"#,
            r#"{"longDescription": ""}"#,
            r#"{"metaTitle": ""}"#,
            r#"{"metaDescription": ""}"#,
            r#"{"priceStandard": 0}"#,
            r#"{"priceDiscount": null}"#,
            r#"{"priceDiscountExpiresAt": null}"#,
        ] {
            assert!(patch(json).has_column_changes(), "{json}");
        }
    }

    #[test]
    fn price_is_exposed_as_an_object_in_camel_case() {
        let price = Price { standard: 1290, discount: Some(990), discount_expires_at: None };
        assert_eq!(
            serde_json::to_value(price).unwrap(),
            serde_json::json!({ "standard": 1290, "discount": 990, "discountExpiresAt": null })
        );
    }
}
