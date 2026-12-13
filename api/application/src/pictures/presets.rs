//! Réglages des photos du site (≈ la config de Vich + les filter_sets de Liip).

use media::{Filter, Media, Size};

/// Aucun fichier produit (photo ou vignette) ne dépasse 100 Ko
pub const MAX_BYTES: usize = 100_000;

/// Fichier envoyé : 20 Mo au plus (une photo de téléphone en fait 3 à 8)
pub const MAX_UPLOAD_BYTES: usize = 20 * 1024 * 1024;
/// Requête d'upload des photos d'un produit (plusieurs fichiers)
pub const MAX_REQUEST_BYTES: usize = 100 * 1024 * 1024;

// Limites cohérentes entre elles, vérifié à la compilation
const _: () = assert!(MAX_UPLOAD_BYTES <= MAX_REQUEST_BYTES && MAX_BYTES < MAX_UPLOAD_BYTES);

/// Photo d'un produit : carré de 1200 px
pub const PRODUCT: Size = Size::new(1200, 1200);
/// Grande photo d'une catégorie (haut de la page catégorie) : 16:9
pub const CATEGORY_LARGE: Size = Size::new(1200, 675);
/// Petite photo d'une catégorie (card)
pub const CATEGORY_SMALL: Size = Size::new(250, 250);

/// Photo d'un produit sur sa card (listes de produits)
pub const PRODUCT_CARD: Filter = Filter::new("product_card", 250, 250);

/// Tous les filtres : `/media/cache/<nom>/…`
pub const FILTERS: &[Filter] = &[PRODUCT_CARD];
/// Filtres préparés dès l'upload d'une photo de produit (n'importe laquelle
/// peut devenir la photo principale)
pub const PRODUCT_FILTERS: &[Filter] = &[PRODUCT_CARD];

pub fn media(root: impl Into<std::path::PathBuf>) -> Media {
    Media::new(root, MAX_BYTES, FILTERS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_filter_prepared_at_upload_is_a_known_filter() {
        for filter in PRODUCT_FILTERS {
            assert!(FILTERS.iter().any(|f| f.name == filter.name), "{}", filter.name);
        }
    }

    #[test]
    fn filter_names_are_unique_and_url_safe() {
        for (i, filter) in FILTERS.iter().enumerate() {
            assert!(filter.name.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'), "{}", filter.name);
            assert!(FILTERS[i + 1..].iter().all(|other| other.name != filter.name));
        }
    }
}
