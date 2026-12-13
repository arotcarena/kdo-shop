use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::presets;
use media::Size;

/// Photo vue par le site : le front en tire l'URL (`/media/pictures/{file}`
/// ou `/media/cache/{filtre}/{file}`) et l'attribut alt.
#[derive(Serialize, Deserialize)]
pub struct PictureRef {
    pub file: String,
    pub alt: String,
}

/// Photo vue par l'admin
#[derive(Serialize, Deserialize)]
pub struct AdminPicture {
    pub id: Uuid,
    /// Nom du fichier d'origine
    pub name: String,
    pub alt: String,
    pub file: String,
    /// Octets
    pub size: i32,
    pub position: i32,
}

/// Photo traitée et enregistrée, à insérer en base
pub struct NewPicture {
    pub name: String,
    pub alt: String,
    pub file: String,
    pub size: i32,
}

/// PUT /admin/products/{id}/pictures/order
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PicturesOrder {
    pub picture_ids: Vec<Uuid>,
}

/// Les deux photos d'une catégorie (`/admin/categories/{id}/pictures/{slot}`)
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum CategorySlot {
    Small,
    Large,
}

impl CategorySlot {
    pub fn size(self) -> Size {
        match self {
            CategorySlot::Small => presets::CATEGORY_SMALL,
            CategorySlot::Large => presets::CATEGORY_LARGE,
        }
    }
}

/// `{ file, alt }` d'une photo (alias de table `$alias`), en JSON Postgres
#[macro_export]
macro_rules! picture_json {
    ($alias:literal) => {
        concat!("json_build_object('file', ", $alias, ".file, 'alt', ", $alias, ".alt)")
    };
}

/// Photo complète pour l'admin (alias de table `$alias`), en JSON Postgres
#[macro_export]
macro_rules! admin_picture_json {
    ($alias:literal) => {
        concat!(
            "json_build_object('id', ", $alias, ".id, 'name', ", $alias, ".name, 'alt', ", $alias,
            ".alt, 'file', ", $alias, ".file, 'size', ", $alias, ".size, 'position', ", $alias, ".position)"
        )
    };
}
