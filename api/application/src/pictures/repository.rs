//! Accès à la table pictures (et aux colonnes small/large_picture_id des
//! catégories). Toutes les requêtes SQL du module sont ici.

use sqlx::PgPool;
use uuid::Uuid;

use super::model::{CategorySlot, NewPicture};

/// Chaîne des slugs d'une catégorie et de ses ancêtres, de la racine à elle :
/// `["bien-etre", "cosmetique"]`. Remontée de l'arbre en SQL récursif.
macro_rules! ancestors_cte {
    ($start:literal) => {
        concat!(
            "WITH RECURSIVE chain (start_id, start_designation, parent_id, slug, depth) AS (",
            $start,
            "
               UNION ALL
                 SELECT ch.start_id, ch.start_designation, parent.parent_id, parent.slug, ch.depth + 1
                 FROM chain ch
                 JOIN categories parent ON parent.id = ch.parent_id
             ) "
        )
    };
}

/// Dossier des photos d'un produit : le chemin de sa catégorie directe la plus
/// profonde (à égalité, la première par désignation). Liste vide s'il n'a pas
/// de catégorie ; None si le produit n'existe pas. Une seule requête.
pub async fn product_directory(db: &PgPool, product_id: Uuid) -> sqlx::Result<Option<Vec<String>>> {
    let (found, slugs): (bool, Vec<String>) = sqlx::query_as(concat!(
        ancestors_cte!(
            "SELECT c.id, c.designation, c.parent_id, c.slug, 0
             FROM product_categories pc
             JOIN categories c ON c.id = pc.category_id
             WHERE pc.product_id = $1 AND NOT pc.inherited"
        ),
        ", main AS (
             SELECT start_id FROM chain
             GROUP BY start_id, start_designation
             ORDER BY max(depth) DESC, start_designation
             LIMIT 1
         )
         SELECT EXISTS (SELECT 1 FROM products WHERE id = $1),
                ARRAY(SELECT slug FROM chain WHERE start_id = (SELECT start_id FROM main) ORDER BY depth DESC)"
    ))
    .bind(product_id)
    .fetch_one(db)
    .await?;
    Ok(found.then_some(slugs))
}

/// Dossier des photos d'une catégorie : son propre chemin. None si elle n'existe pas.
pub async fn category_directory(db: &PgPool, category_id: Uuid) -> sqlx::Result<Option<Vec<String>>> {
    let slugs: Vec<String> = sqlx::query_scalar(concat!(
        ancestors_cte!("SELECT id, designation, parent_id, slug, 0 FROM categories WHERE id = $1"),
        "SELECT slug FROM chain ORDER BY depth DESC"
    ))
    .bind(category_id)
    .fetch_all(db)
    .await?;
    Ok((!slugs.is_empty()).then_some(slugs))
}

/// Verrouille la ligne d'un produit jusqu'à la fin de la transaction (et met
/// à jour son `updated_at`). false si le produit n'existe pas.
///
/// Les modifications des photos d'un même produit passent ainsi l'une après
/// l'autre. La lecture qui suit doit être une **requête séparée** : en READ
/// COMMITTED, chaque requête prend un nouvel instantané, qui voit alors ce
/// qu'a validé la transaction qu'on attendait (une sous-requête dans le
/// RETURNING de l'UPDATE, elle, lirait l'instantané d'avant l'attente).
async fn lock_product(conn: &mut sqlx::PgConnection, product_id: Uuid) -> sqlx::Result<bool> {
    let locked = sqlx::query("UPDATE products SET updated_at = now() WHERE id = $1")
        .bind(product_id)
        .execute(conn)
        .await?;
    Ok(locked.rows_affected() == 1)
}

/// Ajoute des photos à la suite de celles d'un produit (positions max + 1…),
/// dans l'ordre donné. Deux envois simultanés ne peuvent pas prendre les
/// mêmes positions (verrou sur le produit). false si le produit n'existe pas.
pub async fn add_to_product(db: &PgPool, product_id: Uuid, pictures: &[NewPicture]) -> sqlx::Result<bool> {
    let mut tx = db.begin().await?;
    if !lock_product(&mut tx, product_id).await? {
        return Ok(false);
    }
    let last_position: i32 =
        sqlx::query_scalar("SELECT coalesce(max(position), 0) FROM pictures WHERE product_id = $1")
            .bind(product_id)
            .fetch_one(&mut *tx)
            .await?;

    sqlx::query(
        "INSERT INTO pictures (product_id, name, alt, file, size, position)
         SELECT $1, u.name, u.alt, u.file, u.size, ($6 + u.ord)::int
         FROM UNNEST($2::text[], $3::text[], $4::text[], $5::int[]) WITH ORDINALITY AS u(name, alt, file, size, ord)",
    )
    .bind(product_id)
    .bind(pictures.iter().map(|p| p.name.as_str()).collect::<Vec<_>>())
    .bind(pictures.iter().map(|p| p.alt.as_str()).collect::<Vec<_>>())
    .bind(pictures.iter().map(|p| p.file.as_str()).collect::<Vec<_>>())
    .bind(pictures.iter().map(|p| p.size).collect::<Vec<_>>())
    .bind(last_position)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(true)
}

pub enum ReorderOutcome {
    Done,
    NotFound,
    /// La liste ne contient pas exactement les photos du produit
    Invalid,
}

/// Nouvel ordre des photos d'un produit : `picture_ids` doit contenir toutes
/// ses photos, chacune une fois. Une seule requête UPDATE pour toutes.
pub async fn reorder(db: &PgPool, product_id: Uuid, picture_ids: &[Uuid]) -> sqlx::Result<ReorderOutcome> {
    let mut tx = db.begin().await?;
    if !lock_product(&mut tx, product_id).await? {
        return Ok(ReorderOutcome::NotFound);
    }
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM pictures WHERE product_id = $1")
        .bind(product_id)
        .fetch_one(&mut *tx)
        .await?;
    if count != picture_ids.len() as i64 {
        return Ok(ReorderOutcome::Invalid);
    }

    let updated = sqlx::query(
        "UPDATE pictures pi SET position = o.position::int, updated_at = now()
         FROM (SELECT DISTINCT ON (id) id, position FROM unnest($2::uuid[]) WITH ORDINALITY AS u(id, position)) o
         WHERE pi.id = o.id AND pi.product_id = $1",
    )
    .bind(product_id)
    .bind(picture_ids)
    .execute(&mut *tx)
    .await?;
    // Un id en double ou étranger au produit : moins de lignes que prévu
    if updated.rows_affected() != picture_ids.len() as u64 {
        return Ok(ReorderOutcome::Invalid);
    }
    tx.commit().await?;
    Ok(ReorderOutcome::Done)
}

/// Requête de remplacement de la photo `$column` d'une catégorie
macro_rules! replace_category_picture_sql {
    ($column:literal) => {
        concat!(
            "UPDATE categories c SET ", $column, " = $2, updated_at = now()
             FROM (SELECT id, ", $column, " AS old_id FROM categories WHERE id = $1 FOR UPDATE) old
             WHERE c.id = old.id
             RETURNING old.old_id"
        )
    };
}

/// Remplace la petite ou la grande photo d'une catégorie. Renvoie le fichier
/// de l'ancienne photo, à supprimer du disque (`Some(None)` s'il n'y en avait
/// pas), ou None si la catégorie n'existe pas.
pub async fn set_category_picture(
    db: &PgPool,
    category_id: Uuid,
    slot: CategorySlot,
    picture: &NewPicture,
) -> sqlx::Result<Option<Option<String>>> {
    let mut tx = db.begin().await?;
    let picture_id: Uuid = sqlx::query_scalar(
        "INSERT INTO pictures (name, alt, file, size) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(&picture.name)
    .bind(&picture.alt)
    .bind(&picture.file)
    .bind(picture.size)
    .fetch_one(&mut *tx)
    .await?;

    let sql = match slot {
        CategorySlot::Small => replace_category_picture_sql!("small_picture_id"),
        CategorySlot::Large => replace_category_picture_sql!("large_picture_id"),
    };
    let old_id: Option<Option<Uuid>> =
        sqlx::query_scalar(sql).bind(category_id).bind(picture_id).fetch_optional(&mut *tx).await?;
    let Some(old_id) = old_id else {
        // Catégorie introuvable : la transaction est annulée (photo comprise)
        return Ok(None);
    };

    let old_file: Option<String> = match old_id {
        Some(old_id) => {
            sqlx::query_scalar("DELETE FROM pictures WHERE id = $1 RETURNING file")
                .bind(old_id)
                .fetch_optional(&mut *tx)
                .await?
        }
        None => None,
    };
    tx.commit().await?;
    Ok(Some(old_file))
}

/// Supprime une photo et renvoie son fichier (None si elle n'existait pas).
/// Pour un produit, les photos suivantes remontent d'une position (sous le
/// verrou du produit, comme les ajouts) ; pour une catégorie, le champ est
/// vidé par la clé étrangère (ON DELETE SET NULL).
pub async fn delete(db: &PgPool, id: Uuid) -> sqlx::Result<Option<String>> {
    let mut tx = db.begin().await?;
    let owner: Option<Option<Uuid>> = sqlx::query_scalar("SELECT product_id FROM pictures WHERE id = $1")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some(product_id) = owner else {
        return Ok(None);
    };
    if let Some(product_id) = product_id {
        lock_product(&mut tx, product_id).await?;
    }
    let file = sqlx::query_scalar(
        "WITH deleted AS (
             DELETE FROM pictures WHERE id = $1 RETURNING file, product_id, position
         ),
         shifted AS (
             UPDATE pictures pi SET position = pi.position - 1, updated_at = now()
             FROM deleted d
             WHERE pi.product_id = d.product_id AND pi.position > d.position
         )
         SELECT file FROM deleted",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(file)
}
