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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn price_comes_from_the_weight_bracket_upper_bound_included() {
        let home = ShippingMethodKind::Home;
        assert_eq!(home.price_for(0), Some(490));
        assert_eq!(home.price_for(1_000), Some(490));
        assert_eq!(home.price_for(1_001), Some(690));
        assert_eq!(home.price_for(2_000), Some(690));
        assert_eq!(home.price_for(4_999), Some(1_090));
        assert_eq!(home.price_for(10_000), Some(1_490));
    }

    #[test]
    fn unavailable_beyond_the_last_bracket() {
        assert_eq!(ShippingMethodKind::Home.price_for(10_001), None);
    }

    #[test]
    fn brackets_are_sorted_and_prices_increase() {
        for rates in ShippingMethodKind::ALL.iter().map(|kind| kind.rates()) {
            assert!(!rates.is_empty());
            for pair in rates.windows(2) {
                assert!(pair[0].max_grams < pair[1].max_grams);
                assert!(pair[0].price <= pair[1].price);
            }
        }
    }

    #[test]
    fn found_back_from_its_name() {
        for kind in ShippingMethodKind::ALL {
            assert_eq!(ShippingMethodKind::from_name(kind.name()).map(|k| k.name()), Some(kind.name()));
        }
        assert_eq!(ShippingMethodKind::Home.name(), "home");
        assert!(ShippingMethodKind::from_name("relay").is_none());
        assert!(ShippingMethodKind::from_name("").is_none());
    }
}
