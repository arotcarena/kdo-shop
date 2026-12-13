//! Photos : traitement, stockage, filtres et service HTTP.
//! L'équivalent de VichUploaderBundle + LiipImagineBundle, écrit à la main.
//!
//! **Aucun code métier ici** : ni SQL, ni produit, ni catégorie. Le métier
//! (formats du site, filtres, dossier d'une photo) est dans le module
//! `pictures` de l'API et passe tout en paramètre. Crate à part : la
//! séparation est garantie par le compilateur, et elle est compilée optimisée
//! même en dev (voir le Cargo.toml de l'API).
//!
//! Un fichier par responsabilité :
//! - `decode`    : octets → image (JPEG, PNG, WebP uniquement, orientation EXIF)
//! - `resize`    : redimensionnement « cover » à un format exact
//! - `encode`    : image → WebP sous une taille maximale en octets
//! - `naming`    : nom de fichier unique (nom d'origine + suffixe aléatoire)
//! - `partition` : sous-dossiers `part_N` de 100 fichiers au plus (verrou de fichier)
//! - `storage`   : chemins sur le disque, écriture, suppression
//! - `filter`    : filtres nommés (≈ filter_sets de Liip)
//! - `pipeline`  : enchaînement décodage → redimensionnement → encodage
//! - `service`   : `Media`, la façade utilisée par le métier (pool CPU borné)
//! - `multipart` : lecture des fichiers d'un formulaire `multipart/form-data`
//! - `serve`     : `GET /media/*` (fichiers + vignettes générées à la demande)

mod decode;
mod encode;
mod error;
mod filter;
pub mod multipart;
mod naming;
mod partition;
mod pipeline;
mod resize;
pub mod serve;
mod service;
mod storage;

pub use error::MediaError;
/// La version d'`image` utilisée ici, pour fournir une `Source::Image`
pub use image;
pub use filter::Filter;
pub use resize::Size;
pub use service::{Media, Source, Stored, Upload};
