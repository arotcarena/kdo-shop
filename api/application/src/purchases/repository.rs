//! Accès aux tables purchases et purchase_lines.

use sqlx::PgPool;
use uuid::Uuid;

use super::model::NewPurchase;

/// Crée une commande et toutes ses lignes dans une transaction.
/// Toujours 2 requêtes quel que soit le nombre de lignes : les lignes sont
/// insérées en une fois avec `UNNEST` (une colonne = un tableau), jamais dans
/// une boucle.
pub async fn create(db: &PgPool, purchase: &NewPurchase) -> sqlx::Result<Uuid> {
    let mut tx = db.begin().await?;

    let (id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO purchases (
            first_name, last_name, email, phone,
            shipping_first_line, shipping_second_line, shipping_postal_code, shipping_city,
            billing_first_line, billing_second_line, billing_postal_code, billing_city,
            shipping_method_name, shipping_method_price
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
         RETURNING id",
    )
    .bind(&purchase.first_name)
    .bind(&purchase.last_name)
    .bind(&purchase.email)
    .bind(&purchase.phone)
    .bind(&purchase.shipping_address.first_line)
    .bind(&purchase.shipping_address.second_line)
    .bind(&purchase.shipping_address.postal_code)
    .bind(&purchase.shipping_address.city)
    .bind(&purchase.billing_address.first_line)
    .bind(&purchase.billing_address.second_line)
    .bind(&purchase.billing_address.postal_code)
    .bind(&purchase.billing_address.city)
    .bind(&purchase.shipping_method.name)
    .bind(purchase.shipping_method.price)
    .fetch_one(&mut *tx)
    .await?;

    let lines = &purchase.purchase_lines;
    let designations: Vec<&str> = lines.iter().map(|l| l.product_designation.as_str()).collect();
    let unit_prices: Vec<i32> = lines.iter().map(|l| l.unit_price).collect();
    let quantities: Vec<i32> = lines.iter().map(|l| l.quantity).collect();

    sqlx::query(
        "INSERT INTO purchase_lines (purchase_id, product_designation, unit_price, quantity)
         SELECT $1, * FROM UNNEST($2::text[], $3::int[], $4::int[])",
    )
    .bind(id)
    .bind(&designations)
    .bind(&unit_prices)
    .bind(&quantities)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(id)
}
