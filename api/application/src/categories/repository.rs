//! Accès aux tables categories. Toutes les requêtes SQL du module sont ici.

use sqlx::PgPool;

use super::model::{Category, CategoryMenuItem};
use crate::show_content_columns;

/// Toutes les catégories, à plat, pour le menu.
/// Pas de pagination ici : le menu a besoin de l'arbre complet, et le nombre
/// de catégories reste petit (quelques centaines au plus). Une seule requête,
/// 4 colonnes, aucune jointure.
pub async fn list_for_menu(db: &PgPool) -> sqlx::Result<Vec<CategoryMenuItem>> {
    sqlx::query_as::<_, CategoryMenuItem>(
        "SELECT id, parent_id, slug, designation
         FROM categories
         ORDER BY designation",
    )
    .fetch_all(db)
    .await
}

/// Une catégorie par son slug, avec son parent et ses enfants directs,
/// en UNE seule requête :
/// - le parent par sous-requête sur la clé primaire ;
/// - les enfants agrégés en JSON (`json_agg`) via l'index sur parent_id.
pub async fn find_by_slug(db: &PgPool, slug: &str) -> sqlx::Result<Option<Category>> {
    sqlx::query_as::<_, Category>(concat!(
        "SELECT c.id, ",
        show_content_columns!("c"),
        ",
            (SELECT json_build_object('slug', p.slug, 'designation', p.designation)
             FROM categories p
             WHERE p.id = c.parent_id) AS parent,
            (SELECT coalesce(
                        json_agg(json_build_object('slug', ch.slug, 'designation', ch.designation)
                                 ORDER BY ch.designation),
                        '[]'::json)
             FROM categories ch
             WHERE ch.parent_id = c.id) AS children
         FROM categories c
         WHERE c.slug = $1"
    ))
    .bind(slug)
    .fetch_optional(db)
    .await
}
