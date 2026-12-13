//! Filtres nommés, à la LiipImagine : un nom (dans l'URL et le dossier du
//! cache) et un format. Ex. `product_card` → 250 × 250.
//!
//! Le résultat d'un filtre est rangé à côté des originaux, sous le même
//! chemin : `cache/<filtre>/<file>` pour l'original `pictures/<file>`.

use super::Size;

#[derive(Debug, Clone, Copy)]
pub struct Filter {
    pub name: &'static str,
    pub size: Size,
}

impl Filter {
    pub const fn new(name: &'static str, width: u32, height: u32) -> Self {
        Self { name, size: Size::new(width, height) }
    }
}
