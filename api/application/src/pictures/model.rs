use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::presets;
use media::Size;

/// Photo vue par le site : le front en tire l'URL (`/media/files/{file}`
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_slot_is_read_from_the_url_and_gives_its_size() {
        let slot = |s: &str| serde_json::from_value::<CategorySlot>(serde_json::json!(s));
        assert_eq!(slot("small").unwrap().size(), presets::CATEGORY_SMALL);
        assert_eq!(slot("large").unwrap().size(), presets::CATEGORY_LARGE);
        assert!(slot("medium").is_err());
        assert!(slot("Small").is_err());
    }

    #[test]
    fn pictures_order_requires_the_ids() {
        assert!(serde_json::from_str::<PicturesOrder>("{}").is_err());
        assert!(serde_json::from_str::<PicturesOrder>(r#"{"pictureIds": [], "extra": 1}"#).is_err());
        let order: PicturesOrder = serde_json::from_str(r#"{"pictureIds": []}"#).unwrap();
        assert!(order.picture_ids.is_empty());
    }

    #[test]
    fn sql_json_macros_list_the_expected_keys() {
        assert_eq!(picture_json!("pi"), "json_build_object('file', pi.file, 'alt', pi.alt)");
        let admin = admin_picture_json!("x");
        for key in ["'id', x.id", "'name', x.name", "'alt', x.alt", "'file', x.file", "'size', x.size", "'position', x.position"] {
            assert!(admin.contains(key), "{key}");
        }
    }
}
