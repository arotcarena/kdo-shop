//! Accès aux tables products et product_categories.
//! Toutes les requêtes SQL du module sont ici.

use sqlx::{PgConnection, PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

use super::model::{AdminProduct, AdminProductListItem, Product, ProductCard, ProductPatch};
use crate::{admin_picture_json, picture_json, show_content_columns, validation::slugify};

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

/// Photo principale d'un produit (alias `p`) : la position la plus basse, lue
/// dans l'index (product_id, position) INCLUDE (file, alt), sans la table.
macro_rules! main_picture_column {
    () => {
        concat!(
            "(SELECT ", picture_json!("pi"), " FROM pictures pi
              WHERE pi.product_id = p.id ORDER BY pi.position LIMIT 1) AS picture"
        )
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
                ", ",
                main_picture_column!(),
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
                ", ",
                main_picture_column!(),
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

/// Un produit par son slug, avec ses catégories (directes) agrégées en JSON :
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
             -- Uniquement les catégories choisies, pas les ancêtres hérités
             WHERE pc.product_id = p.id AND NOT pc.inherited) AS categories,
            (SELECT coalesce(json_agg(",
        picture_json!("pi"),
        " ORDER BY pi.position), '[]'::json)
             FROM pictures pi
             WHERE pi.product_id = p.id) AS pictures
         FROM products p
         WHERE p.slug = $1"
    ))
    .bind(slug)
    .fetch_optional(db)
    .await
}

// --- Admin --------------------------------------------------------------------

/// Requête de la liste admin, avec ou sans filtre (prix brut : remise même expirée)
macro_rules! admin_list_sql {
    ($filter:literal) => {
        concat!(
            "SELECT p.id, p.slug, p.designation, p.price_standard, p.price_discount, p.price_discount_expires_at, ",
            main_picture_column!(),
            ", p.updated_at
             FROM products p ",
            $filter,
            " ORDER BY p.id DESC LIMIT $1 OFFSET $2"
        )
    };
}

/// Liste de l'admin : du plus récent au plus ancien, recherche « contient » sur
/// la désignation (index trigramme), pagination par numéro de page.
/// La page et le total sont lus **en parallèle** (deux connexions du pool).
/// Requête sans filtre quand il n'y a pas de recherche : plan optimal dans les deux cas.
pub async fn admin_list(
    db: &PgPool,
    search: Option<&str>,
    limit: i64,
    offset: i64,
) -> sqlx::Result<(Vec<AdminProductListItem>, i64)> {
    let (list_sql, count_sql) = if search.is_some() {
        (admin_list_sql!("WHERE p.designation ILIKE $3"), "SELECT count(*) FROM products WHERE designation ILIKE $1")
    } else {
        (admin_list_sql!(""), "SELECT count(*) FROM products")
    };

    let mut list = sqlx::query_as::<_, AdminProductListItem>(list_sql).bind(limit).bind(offset);
    let mut count = sqlx::query_scalar::<_, i64>(count_sql);
    if let Some(search) = search {
        list = list.bind(search);
        count = count.bind(search);
    }
    tokio::try_join!(list.fetch_all(db), count.fetch_one(db))
}

/// Un produit pour le formulaire d'édition, avec ses catégories directes.
pub async fn admin_find_by_id(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<AdminProduct>> {
    sqlx::query_as::<_, AdminProduct>(concat!(
        "SELECT p.id, ",
        show_content_columns!("p"),
        ", p.price_standard, p.price_discount, p.price_discount_expires_at,
            ARRAY(SELECT pc.category_id FROM product_categories pc
                  WHERE pc.product_id = p.id AND NOT pc.inherited) AS category_ids,
            (SELECT coalesce(json_agg(",
        admin_picture_json!("pi"),
        " ORDER BY pi.position), '[]'::json)
             FROM pictures pi
             WHERE pi.product_id = p.id) AS pictures
         FROM products p
         WHERE p.id = $1"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// Crée un produit à partir de sa seule désignation. Slug déduit de la
/// désignation ; s'il est déjà pris, on lui ajoute un suffixe tiré de l'id.
pub async fn admin_create(db: &PgPool, designation: &str) -> sqlx::Result<Uuid> {
    let id = Uuid::now_v7();
    let base_slug = slugify(designation);
    // Fin de l'UUID v7 = bits aléatoires
    let fallback_slug = format!("{base_slug}-{}", &id.simple().to_string()[26..]);

    for slug in [&base_slug, &fallback_slug] {
        let inserted = sqlx::query(
            "INSERT INTO products (id, slug, designation, short_description, long_description,
                                   meta_title, meta_description, price_standard)
             VALUES ($1, $2, $3, '', '', $3, '', 0)
             ON CONFLICT (slug) DO NOTHING",
        )
        .bind(id)
        .bind(slug)
        .bind(designation)
        .execute(db)
        .await?;
        if inserted.rows_affected() == 1 {
            return Ok(id);
        }
    }
    Err(sqlx::Error::RowNotFound)
}

/// Applique un PATCH : une seule requête UPDATE avec uniquement les colonnes
/// envoyées, puis, si besoin, les catégories. Le tout dans une transaction.
/// Renvoie le produit à jour (None si l'id n'existe pas).
pub async fn admin_update(db: &PgPool, id: Uuid, patch: &ProductPatch) -> sqlx::Result<Option<AdminProduct>> {
    let mut tx = db.begin().await?;

    // Toujours au moins `updated_at` : vérifie aussi que le produit existe
    let mut update: QueryBuilder<Postgres> = QueryBuilder::new("UPDATE products SET updated_at = now()");
    if patch.has_column_changes() {
        macro_rules! set {
            ($column:literal, $value:expr) => {
                if let Some(value) = $value {
                    update.push(concat!(", ", $column, " = ")).push_bind(value);
                }
            };
        }
        set!("slug", &patch.slug);
        set!("designation", &patch.designation);
        set!("short_description", &patch.short_description);
        set!("long_description", &patch.long_description);
        set!("meta_title", &patch.meta_title);
        set!("meta_description", &patch.meta_description);
        set!("price_standard", patch.price_standard);
        set!("price_discount", patch.price_discount);
        set!("price_discount_expires_at", patch.price_discount_expires_at);
    }
    update.push(" WHERE id = ").push_bind(id);
    if update.build().execute(&mut *tx).await?.rows_affected() == 0 {
        return Ok(None);
    }

    if let Some(category_ids) = &patch.category_ids {
        set_categories(&mut tx, id, category_ids).await?;
    }

    let product = admin_find_by_id(&mut tx, id).await?;
    tx.commit().await?;
    Ok(product)
}

/// Supprime un produit et renvoie les fichiers de ses photos, à supprimer du
/// disque (None si le produit n'existait pas). Ses liens avec les catégories
/// et ses photos partent avec lui (ON DELETE CASCADE) ; les photos sont
/// supprimées explicitement d'abord pour récupérer leurs fichiers.
pub async fn admin_delete(db: &PgPool, id: Uuid) -> sqlx::Result<Option<Vec<String>>> {
    let mut tx = db.begin().await?;
    let files: Vec<String> = sqlx::query_scalar("DELETE FROM pictures WHERE product_id = $1 RETURNING file")
        .bind(id)
        .fetch_all(&mut *tx)
        .await?;
    let result = sqlx::query("DELETE FROM products WHERE id = $1").bind(id).execute(&mut *tx).await?;
    if result.rows_affected() == 0 {
        return Ok(None);
    }
    tx.commit().await?;
    Ok(Some(files))
}

/// Remplace les catégories directes d'un produit, puis recalcule ses liens hérités.
async fn set_categories(conn: &mut PgConnection, product_id: Uuid, category_ids: &[Uuid]) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM product_categories WHERE product_id = $1")
        .bind(product_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "INSERT INTO product_categories (category_id, product_id, inherited)
         SELECT DISTINCT unnest($2::uuid[]), $1, false",
    )
    .bind(product_id)
    .bind(category_ids)
    .execute(&mut *conn)
    .await?;
    rebuild_inherited_links(conn, &[product_id]).await
}

/// Recalcule les liens hérités (catégories ancêtres) des produits donnés à
/// partir de leurs liens directs. À appeler dès que les liens directs ou
/// l'arbre des catégories changent. 2 requêtes, quel que soit le nombre de
/// produits (remontée de l'arbre en SQL récursif).
pub async fn rebuild_inherited_links(conn: &mut PgConnection, product_ids: &[Uuid]) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM product_categories WHERE inherited AND product_id = ANY($1)")
        .bind(product_ids)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "WITH RECURSIVE ancestors (product_id, category_id) AS (
             SELECT pc.product_id, c.parent_id
             FROM product_categories pc
             JOIN categories c ON c.id = pc.category_id
             WHERE pc.product_id = ANY($1) AND NOT pc.inherited AND c.parent_id IS NOT NULL
           UNION
             SELECT a.product_id, c.parent_id
             FROM ancestors a
             JOIN categories c ON c.id = a.category_id
             WHERE c.parent_id IS NOT NULL
         )
         INSERT INTO product_categories (category_id, product_id, inherited)
         SELECT category_id, product_id, true FROM ancestors
         -- Déjà liée directement : on garde le lien direct
         ON CONFLICT (category_id, product_id) DO NOTHING",
    )
    .bind(product_ids)
    .execute(&mut *conn)
    .await?;
    Ok(())
}
