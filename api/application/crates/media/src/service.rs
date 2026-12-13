//! `Media` : la façade utilisée par le métier (handlers, fixtures, imports).
//!
//! Le traitement d'image est du calcul pur (plusieurs dizaines de ms pour une
//! photo de 1200 px) : il tourne dans `spawn_blocking`, jamais sur les threads
//! qui répondent aux requêtes, et un sémaphore limite les traitements
//! simultanés au nombre de cœurs. Un gros upload (ou un import) ne peut donc
//! pas ralentir le reste de l'API.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use axum::body::Bytes;
use image::DynamicImage;
use tokio::sync::Semaphore;

use super::{Filter, MediaError, Size, pipeline, storage::{Storage, is_safe_relative_path}};

/// Format de tous les fichiers produits
pub const EXTENSION: &str = "webp";

#[derive(Clone)]
pub struct Media(Arc<Inner>);

struct Inner {
    storage: Storage,
    /// Tous les filtres connus (pour les URLs `/media/cache/<filtre>/…`)
    filters: &'static [Filter],
    /// Taille maximale de tout fichier produit, en octets
    max_bytes: usize,
    /// Traitements d'image simultanés : autant que de cœurs
    cpu: Semaphore,
}

/// L'image à enregistrer
pub enum Source {
    /// Fichier envoyé (JPEG, PNG ou WebP), vérifié et décodé par `Media`
    Bytes(Bytes),
    /// Image déjà en mémoire (import, fixtures)
    Image(DynamicImage),
}

pub struct Upload {
    pub source: Source,
    /// Nom du fichier d'origine : sert de base au nom enregistré
    pub original_name: String,
    /// Dossier de rangement (ex. `["bien-etre", "cosmetique"]`), les `part_N` sont ajoutés en dessous
    pub directory: Vec<String>,
    /// Format exact du fichier enregistré
    pub size: Size,
    /// Filtres à préparer tout de suite (les autres le seront à la demande)
    pub filters: &'static [Filter],
}

/// Fichier enregistré
#[derive(Debug)]
pub struct Stored {
    /// Chemin relatif : `bien-etre/cosmetique/part_1/creme-k3x9a2bq.webp`
    pub file: String,
    /// Taille en octets
    pub size: usize,
}

impl Media {
    pub fn new(root: impl Into<PathBuf>, max_bytes: usize, filters: &'static [Filter]) -> Self {
        let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
        Self(Arc::new(Inner { storage: Storage::new(root), filters, max_bytes, cpu: Semaphore::new(cores) }))
    }

    pub fn root(&self) -> &Path {
        self.0.storage.root()
    }

    /// Vérifie, redimensionne, convertit en WebP, enregistre, et prépare les filtres demandés.
    pub async fn store(&self, upload: Upload) -> Result<Stored, MediaError> {
        self.cpu_job(move |inner| {
            let image = match upload.source {
                Source::Bytes(bytes) => pipeline::load(&bytes)?,
                Source::Image(image) => pipeline::normalize(image),
            };
            let processed = pipeline::process(&image, upload.size, inner.max_bytes, upload.filters)?;
            let file = inner.storage.store(&upload.directory, &upload.original_name, EXTENSION, &processed.webp)?;
            for (filter, webp) in &processed.filtered {
                if let Err(error) = inner.storage.write_cached(filter, &file, webp) {
                    let _ = inner.storage.remove(&file, inner.filters.iter().map(|f| f.name));
                    return Err(error.into());
                }
            }
            Ok(Stored { file, size: processed.webp.len() })
        })
        .await
    }

    /// Supprime des fichiers et les résultats de tous leurs filtres.
    /// Les erreurs sont loggées, sans faire échouer l'appelant (la base, elle,
    /// est déjà à jour : un fichier orphelin ne gêne personne).
    pub async fn remove(&self, files: Vec<String>) {
        if files.is_empty() {
            return;
        }
        let inner = self.0.clone();
        let result = tokio::task::spawn_blocking(move || {
            for file in files {
                if let Err(error) = inner.storage.remove(&file, inner.filters.iter().map(|f| f.name)) {
                    tracing::warn!(%error, file, "suppression d'une photo impossible");
                }
            }
        })
        .await;
        if let Err(error) = result {
            tracing::error!(%error, "suppression de photos interrompue");
        }
    }

    /// Résultat du filtre `filter` pour l'original `file`, généré et mis en
    /// cache sur le disque (≈ résolution à la demande de Liip).
    /// None si le filtre ou l'original n'existe pas.
    pub async fn filtered(&self, filter: &str, file: &str) -> Result<Option<Vec<u8>>, MediaError> {
        let Some(filter) = self.0.filters.iter().find(|f| f.name == filter).copied() else {
            return Ok(None);
        };
        if !is_safe_relative_path(file) || !file.ends_with(EXTENSION) {
            return Ok(None);
        }
        let file = file.to_owned();
        self.cpu_job(move |inner| {
            let original = match std::fs::read(inner.storage.original_path(&file)) {
                Ok(bytes) => bytes,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                Err(error) => return Err(error.into()),
            };
            let webp = match pipeline::filter(&original, filter, inner.max_bytes) {
                Ok(webp) => webp,
                // Le fichier n'est pas une image valide : comme s'il n'existait pas
                Err(error) if error.is_client_error() => return Ok(None),
                Err(error) => return Err(error),
            };
            inner.storage.write_cached(filter.name, &file, &webp)?;
            Ok(Some(webp))
        })
        .await
    }

    /// Lance un traitement CPU sur le pool bloquant, une fois une place libre
    async fn cpu_job<T: Send + 'static>(
        &self,
        job: impl FnOnce(&Inner) -> Result<T, MediaError> + Send + 'static,
    ) -> Result<T, MediaError> {
        let _permit = self.0.cpu.acquire().await.expect("sémaphore jamais fermé");
        let inner = self.0.clone();
        tokio::task::spawn_blocking(move || job(&inner)).await.map_err(|error| MediaError::Io(std::io::Error::other(error)))?
    }
}
