use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Adresse postale (Address).
/// Stockée en colonnes préfixées (`shipping_*`, `billing_*`) dans la table
/// purchases : pas de table ni de jointure séparées.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Address {
    pub first_line: String,
    pub second_line: Option<String>,
    /// 5 caractères (code postal français), vérifié par la base
    pub postal_code: String,
    pub city: String,
}

/// Mode de livraison retenu pour une commande (ShippingMethod) : le nom de la
/// méthode choisie parmi la configuration en dur (`crate::shipping`) et le
/// prix calculé au checkout, en centimes. Colonnes `shipping_method_*`.
#[derive(Serialize, Deserialize)]
pub struct ShippingMethod {
    pub name: String,
    pub price: i32,
}

/// Ligne de commande : instantané du produit au moment de l'achat.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseLine {
    pub product_designation: String,
    /// Prix unitaire en centimes
    pub unit_price: i32,
    pub quantity: i32,
}

/// Commande complète.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Purchase {
    pub id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: String,
    pub shipping_address: Address,
    pub billing_address: Address,
    pub shipping_method: ShippingMethod,
    pub purchase_lines: Vec<PurchaseLine>,
    pub paid_at: Option<DateTime<Utc>>,
    pub sent_at: Option<DateTime<Utc>>,
    pub delivered_at: Option<DateTime<Utc>>,
    pub cancelled_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Données nécessaires pour créer une commande (checkout).
pub struct NewPurchase {
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: String,
    pub shipping_address: Address,
    pub billing_address: Address,
    pub shipping_method: ShippingMethod,
    pub purchase_lines: Vec<PurchaseLine>,
}
