//! Modes de livraison : configuration en dur dans le code.
//!
//! Au checkout, le client choisit une méthode parmi celles disponibles (au
//! début uniquement `Home`). Le prix est lu dans la grille de la méthode
//! d'après le poids total de la commande, puis copié dans la commande
//! (`purchases::model::ShippingMethod`) : modifier la grille ensuite ne
//! change pas les commandes passées.
//!
//! Tout est en `const` : aucune allocation, aucune lecture en base.

// Pas encore utilisé : servira au checkout
#![allow(dead_code)]

/// Méthodes de livraison proposées au client
#[derive(Clone, Copy)]
pub enum ShippingMethodKind {
    /// Livraison à domicile
    Home,
}

/// Une tranche de la grille : jusqu'à `max_grams` inclus → `price` centimes
struct WeightRate {
    max_grams: u32,
    price: i32,
}

/// Grille de la livraison à domicile.
/// ⚠️ Prix d'exemple, à remplacer par les vrais tarifs.
const HOME_RATES: &[WeightRate] = &[
    WeightRate { max_grams: 1_000, price: 490 },
    WeightRate { max_grams: 2_000, price: 690 },
    WeightRate { max_grams: 3_000, price: 890 },
    WeightRate { max_grams: 5_000, price: 1_090 },
    WeightRate { max_grams: 10_000, price: 1_490 },
];

impl ShippingMethodKind {
    /// Méthodes proposées au checkout
    pub const ALL: &[ShippingMethodKind] = &[ShippingMethodKind::Home];

    /// Nom enregistré dans la commande (`shipping_method_name`)
    pub const fn name(self) -> &'static str {
        match self {
            ShippingMethodKind::Home => "home",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.name() == name)
    }

    const fn rates(self) -> &'static [WeightRate] {
        match self {
            ShippingMethodKind::Home => HOME_RATES,
        }
    }

    /// Prix en centimes pour un poids total en grammes.
    /// `None` si le poids dépasse la dernière tranche (méthode indisponible).
    pub fn price_for(self, weight_grams: u32) -> Option<i32> {
        self.rates()
            .iter()
            .find(|rate| weight_grams <= rate.max_grams)
            .map(|rate| rate.price)
    }
}
