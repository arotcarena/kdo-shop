//! Accès aux tables products et product_categories.
//! Toutes les requêtes SQL du module sont ici.

use sqlx::PgPool;
use uuid::Uuid;

use super::model::{Product, ProductCard};
use crate::show_content_columns;

/// Colonnes du prix (alias de table `p`). La remise n'est renvoyée que si elle
/// est encore valable : calcul fait par Postgres, sur la ligne déjà lue.
macro_rules! price_columns {
    () => {
        "p.price_standard,
         CASE WHEN p.price_discount_expires_at IS NULL OR p.price_discount_expires_at > now()
              THEN p.price_discount END AS price_discount,
         CASE WHEN p.price_discount_expires_at > now()
              THEN p.price_discount_expires_at END AS price_discount_expires_at"
    };
}

/// Produits liés à une catégorie (par son slug), pagination par curseur.
///
/// Une seule requête : le slug est résolu par sous-requête (index unique),
/// puis la clé primaire (category_id, product_id) de product_categories donne
/// directement les produits dans l'ordre, sans tri. Chaque produit est ensuite
/// lu par sa clé primaire. Coût constant quelle que soit la page.
///
/// Slug inconnu → liste vide (le front aura déjà eu la 404 sur la catégorie).
pub async fn list_by_category(
    db: &PgPool,
    category_slug: &str,
    after: Option<Uuid>,
    limit: i64,
) -> sqlx::Result<Vec<ProductCard>> {
    // Deux requêtes distinctes plutôt qu'un `$2 IS NULL OR …` : plan toujours optimal
    match after {
        Some(after) => {
            sqlx::query_as::<_, ProductCard>(concat!(
                "SELECT p.id, p.slug, p.designation, p.short_description, ",
                price_columns!(),
                "
                 FROM product_categories pc
                 JOIN products p ON p.id = pc.product_id
                 WHERE pc.category_id = (SELECT id FROM categories WHERE slug = $1)
                   AND pc.product_id > $2
                 ORDER BY pc.product_id
                 LIMIT $3"
            ))
            .bind(category_slug)
            .bind(after)
            .bind(limit)
            .fetch_all(db)
            .await
        }
        None => {
            sqlx::query_as::<_, ProductCard>(concat!(
                "SELECT p.id, p.slug, p.designation, p.short_description, ",
                price_columns!(),
                "
                 FROM product_categories pc
                 JOIN products p ON p.id = pc.product_id
                 WHERE pc.category_id = (SELECT id FROM categories WHERE slug = $1)
                 ORDER BY pc.product_id
                 LIMIT $2"
            ))
            .bind(category_slug)
            .bind(limit)
            .fetch_all(db)
            .await
        }
    }
}

/// Un produit par son slug, avec ses catégories agrégées en JSON :
/// une seule requête, aucun N+1.
pub async fn find_by_slug(db: &PgPool, slug: &str) -> sqlx::Result<Option<Product>> {
    sqlx::query_as::<_, Product>(concat!(
        "SELECT p.id, ",
        show_content_columns!("p"),
        ", ",
        price_columns!(),
        ",
            (SELECT coalesce(
                        json_agg(json_build_object('slug', c.slug, 'designation', c.designation)
                                 ORDER BY c.designation),
                        '[]'::json)
             FROM product_categories pc
             JOIN categories c ON c.id = pc.category_id
             WHERE pc.product_id = p.id) AS categories
         FROM products p
         WHERE p.slug = $1"
    ))
    .bind(slug)
    .fetch_optional(db)
    .await
}
