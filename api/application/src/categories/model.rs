use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use uuid::Uuid;

use crate::show_content::ShowContent;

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
    pub children: Json<Vec<CategoryLink>>,
}
