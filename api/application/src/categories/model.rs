use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use uuid::Uuid;

use crate::{
    pictures::model::{AdminPicture, PictureRef},
    show_content::ShowContent,
    validation::nullable,
};

/// Entrée du menu : le strict minimum pour construire l'arbre côté front.
/// L'arbre est envoyé à plat (parentId) : c'est plus léger qu'un JSON imbriqué
/// et le front reconstruit les enfants en une passe.
#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CategoryMenuItem {
    pub id: Uuid,
    pub parent_id: Option<Uuid>,
    pub slug: String,
    pub designation: String,
}

/// Lien léger vers une catégorie (parent, enfants, catégories d'un produit).
#[derive(Serialize, Deserialize)]
pub struct CategoryLink {
    pub slug: String,
    pub designation: String,
}

/// Sous-catégorie sur la page d'une catégorie : affichée en card, avec sa petite photo
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryCard {
    pub slug: String,
    pub designation: String,
    pub small_picture: Option<PictureRef>,
}

/// Page category_show : le contenu complet, le parent et les enfants directs.
#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: Uuid,
    #[sqlx(flatten)]
    #[serde(flatten)]
    pub content: ShowContent,
    /// ManyToOne parent (null pour une catégorie racine)
    pub parent: Option<Json<CategoryLink>>,
    /// OneToMany children, triés par désignation
    pub children: Json<Vec<CategoryCard>>,
    /// Photo de la card de la catégorie
    pub small_picture: Option<Json<PictureRef>>,
    /// Photo du haut de la page catégorie
    pub large_picture: Option<Json<PictureRef>>,
}

// --- Admin --------------------------------------------------------------------

/// Catégorie dans la liste de l'admin
#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AdminCategoryListItem {
    pub id: Uuid,
    pub slug: String,
    pub designation: String,
    /// Désignation du parent (null pour une catégorie racine)
    pub parent_designation: Option<String>,
    pub updated_at: DateTime<Utc>,
}

/// Catégorie dans le formulaire d'édition de l'admin
#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AdminCategory {
    pub id: Uuid,
    pub parent_id: Option<Uuid>,
    #[sqlx(flatten)]
    #[serde(flatten)]
    pub content: ShowContent,
    pub small_picture: Option<Json<AdminPicture>>,
    pub large_picture: Option<Json<AdminPicture>>,
}

/// POST /admin/categories
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewCategory {
    pub designation: String,
    pub parent_id: Option<Uuid>,
}

/// PATCH /admin/categories/{id} : uniquement les champs envoyés sont modifiés
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CategoryPatch {
    pub slug: Option<String>,
    pub designation: Option<String>,
    pub short_description: Option<String>,
    pub long_description: Option<String>,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    /// `null` pour en faire une catégorie racine
    #[serde(default, deserialize_with = "nullable")]
    pub parent_id: Option<Option<Uuid>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_distinguishes_moving_to_the_root_from_not_moving() {
        let parse = |json: &str| serde_json::from_str::<CategoryPatch>(json).unwrap().parent_id;
        let id = Uuid::now_v7();
        assert_eq!(parse("{}"), None);
        assert_eq!(parse(r#"{"parentId": null}"#), Some(None));
        assert_eq!(parse(&format!(r#"{{"parentId": "{id}"}}"#)), Some(Some(id)));
    }

    #[test]
    fn patch_refuses_unknown_fields() {
        assert!(serde_json::from_str::<CategoryPatch>(r#"{"parent": null}"#).is_err());
    }

    #[test]
    fn new_category_parent_is_optional() {
        let new: NewCategory = serde_json::from_str(r#"{"designation": "Maison"}"#).unwrap();
        assert_eq!((new.designation.as_str(), new.parent_id), ("Maison", None));
    }
}
