//! Accès aux tables categories. Toutes les requêtes SQL du module sont ici.

use sqlx::{PgConnection, PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

use super::model::{AdminCategory, AdminCategoryListItem, Category, CategoryMenuItem, CategoryPatch};
use crate::{
    admin_picture_json, picture_json, products::repository::rebuild_inherited_links, show_content_columns,
    validation::slugify,
};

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
/// - les enfants agrégés en JSON (`json_agg`) via l'index sur parent_id ;
/// - les photos (la sienne et celles des enfants) par clé primaire.
pub async fn find_by_slug(db: &PgPool, slug: &str) -> sqlx::Result<Option<Category>> {
    sqlx::query_as::<_, Category>(concat!(
        "SELECT c.id, ",
        show_content_columns!("c"),
        ",
            (SELECT json_build_object('slug', p.slug, 'designation', p.designation)
             FROM categories p
             WHERE p.id = c.parent_id) AS parent,
            (SELECT coalesce(
                        json_agg(json_build_object(
                                     'slug', ch.slug,
                                     'designation', ch.designation,
                                     'smallPicture', (SELECT ",
        picture_json!("pi"),
        " FROM pictures pi WHERE pi.id = ch.small_picture_id))
                                 ORDER BY ch.designation),
                        '[]'::json)
             FROM categories ch
             WHERE ch.parent_id = c.id) AS children,
            (SELECT ",
        picture_json!("pi"),
        " FROM pictures pi WHERE pi.id = c.small_picture_id) AS small_picture,
            (SELECT ",
        picture_json!("pi"),
        " FROM pictures pi WHERE pi.id = c.large_picture_id) AS large_picture
         FROM categories c
         WHERE c.slug = $1"
    ))
    .bind(slug)
    .fetch_optional(db)
    .await
}

// --- Admin --------------------------------------------------------------------

/// Requête de la liste admin, avec ou sans filtre
macro_rules! admin_list_sql {
    ($filter:literal) => {
        concat!(
            "SELECT c.id, c.slug, c.designation, p.designation AS parent_designation, c.updated_at
             FROM categories c
             LEFT JOIN categories p ON p.id = c.parent_id ",
            $filter,
            " ORDER BY c.designation, c.id LIMIT $1 OFFSET $2"
        )
    };
}

/// Liste de l'admin : par désignation, recherche « contient » (index
/// trigramme), pagination par numéro de page. Page et total lus en parallèle.
pub async fn admin_list(
    db: &PgPool,
    search: Option<&str>,
    limit: i64,
    offset: i64,
) -> sqlx::Result<(Vec<AdminCategoryListItem>, i64)> {
    let (list_sql, count_sql) = if search.is_some() {
        (admin_list_sql!("WHERE c.designation ILIKE $3"), "SELECT count(*) FROM categories WHERE designation ILIKE $1")
    } else {
        (admin_list_sql!(""), "SELECT count(*) FROM categories")
    };

    let mut list = sqlx::query_as::<_, AdminCategoryListItem>(list_sql).bind(limit).bind(offset);
    let mut count = sqlx::query_scalar::<_, i64>(count_sql);
    if let Some(search) = search {
        list = list.bind(search);
        count = count.bind(search);
    }
    tokio::try_join!(list.fetch_all(db), count.fetch_one(db))
}

pub async fn admin_find_by_id(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<AdminCategory>> {
    sqlx::query_as::<_, AdminCategory>(concat!(
        "SELECT c.id, c.parent_id, ",
        show_content_columns!("c"),
        ",
            (SELECT ",
        admin_picture_json!("pi"),
        " FROM pictures pi WHERE pi.id = c.small_picture_id) AS small_picture,
            (SELECT ",
        admin_picture_json!("pi"),
        " FROM pictures pi WHERE pi.id = c.large_picture_id) AS large_picture
         FROM categories c WHERE c.id = $1"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// Crée une catégorie à partir de sa désignation (et de son parent).
/// Slug déduit de la désignation, suffixé s'il est déjà pris.
pub async fn admin_create(db: &PgPool, designation: &str, parent_id: Option<Uuid>) -> sqlx::Result<Uuid> {
    let id = Uuid::now_v7();
    let base_slug = slugify(designation);
    let fallback_slug = format!("{base_slug}-{}", &id.simple().to_string()[26..]);

    for slug in [&base_slug, &fallback_slug] {
        let inserted = sqlx::query(
            "INSERT INTO categories (id, parent_id, slug, designation, short_description, long_description,
                                     meta_title, meta_description)
             VALUES ($1, $2, $3, $4, '', '', $4, '')
             ON CONFLICT (slug) DO NOTHING",
        )
        .bind(id)
        .bind(parent_id)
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

// Pas de Box sur `Updated` (suggestion de Clippy) : la valeur n'est renvoyée
// qu'une fois, copier 400 octets coûte moins qu'une allocation sur le tas.
#[allow(clippy::large_enum_variant)]
pub enum UpdateOutcome {
    Updated(AdminCategory),
    NotFound,
    /// Le nouveau parent est la catégorie elle-même ou l'une de ses descendantes
    ParentCycle,
}

/// Sous-arbre d'une catégorie (elle comprise, id en $1), en SQL récursif
macro_rules! subtree_cte {
    () => {
        "WITH RECURSIVE subtree AS (
            SELECT id FROM categories WHERE id = $1
          UNION ALL
            SELECT c.id FROM categories c JOIN subtree s ON c.parent_id = s.id
        ) "
    };
}

/// Applique un PATCH dans une transaction. Si le parent change, les liens
/// hérités des produits du sous-arbre sont recalculés (leurs ancêtres changent).
pub async fn admin_update(db: &PgPool, id: Uuid, patch: &CategoryPatch) -> sqlx::Result<UpdateOutcome> {
    let mut tx = db.begin().await?;

    if let Some(Some(parent_id)) = patch.parent_id {
        let cycle: bool =
            sqlx::query_scalar(concat!(subtree_cte!(), "SELECT EXISTS (SELECT 1 FROM subtree WHERE id = $2)"))
                .bind(id)
                .bind(parent_id)
                .fetch_one(&mut *tx)
                .await?;
        if cycle {
            return Ok(UpdateOutcome::ParentCycle);
        }
    }

    let mut update: QueryBuilder<Postgres> = QueryBuilder::new("UPDATE categories SET updated_at = now()");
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
    set!("parent_id", patch.parent_id);
    update.push(" WHERE id = ").push_bind(id);
    if update.build().execute(&mut *tx).await?.rows_affected() == 0 {
        return Ok(UpdateOutcome::NotFound);
    }

    if patch.parent_id.is_some() {
        let product_ids: Vec<Uuid> = sqlx::query_scalar(concat!(
            subtree_cte!(),
            "SELECT DISTINCT pc.product_id FROM product_categories pc
             WHERE NOT pc.inherited AND pc.category_id IN (SELECT id FROM subtree)"
        ))
        .bind(id)
        .fetch_all(&mut *tx)
        .await?;
        rebuild_inherited_links(&mut tx, &product_ids).await?;
    }

    let category = admin_find_by_id(&mut tx, id).await?;
    tx.commit().await?;
    Ok(category.map_or(UpdateOutcome::NotFound, UpdateOutcome::Updated))
}

/// Supprime une catégorie. Une catégorie qui a des sous-catégories ne peut pas
/// être supprimée (ON DELETE RESTRICT → erreur 23001, à traiter par l'appelant).
/// Les produits qui y étaient liés directement perdent ce lien, et leurs liens
/// hérités sont recalculés. Ses photos sont supprimées : renvoie leurs
/// fichiers, à supprimer du disque (None si la catégorie n'existait pas).
pub async fn admin_delete(db: &PgPool, id: Uuid) -> sqlx::Result<Option<Vec<String>>> {
    let mut tx = db.begin().await?;
    let product_ids: Vec<Uuid> =
        sqlx::query_scalar("SELECT product_id FROM product_categories WHERE category_id = $1 AND NOT inherited")
            .bind(id)
            .fetch_all(&mut *tx)
            .await?;
    let picture_ids: Option<(Option<Uuid>, Option<Uuid>)> =
        sqlx::query_as("DELETE FROM categories WHERE id = $1 RETURNING small_picture_id, large_picture_id")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    let Some((small, large)) = picture_ids else {
        return Ok(None);
    };
    let picture_ids: Vec<Uuid> = small.into_iter().chain(large).collect();
    let files: Vec<String> = sqlx::query_scalar("DELETE FROM pictures WHERE id = ANY($1) RETURNING file")
        .bind(&picture_ids)
        .fetch_all(&mut *tx)
        .await?;
    rebuild_inherited_links(&mut tx, &product_ids).await?;
    tx.commit().await?;
    Ok(Some(files))
}
