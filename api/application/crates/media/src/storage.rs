//! Emplacement des fichiers sur le disque :
//!
//! ```text
//! <root>/files/dir_1/dir_4/dir_17/<nom>.webp                 ← tous les fichiers enregistrés
//! <root>/cache/<filtre>/dir_1/dir_4/dir_17/<nom>.webp        ← les résultats des filtres
//! ```
//!
//! Le chemin relatif `dir_1/dir_4/dir_17/<nom>.webp` (« file ») est ce que
//! le métier enregistre en base et ce que le front met dans les URLs.
//!
//! Les filtres ont leur propre arborescence, calquée sur celle des
//! originaux : ils ne comptent pas dans les 99 entrées par dossier, et le
//! cache entier peut être supprimé (il se régénère) sans toucher aux originaux.
//!
//! Le stockage ne sait rien des images : il range des octets. Un futur type
//! de fichier (PDF…) passera par ici tel quel.

use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

use super::{naming::unique_name, sharding};

const ORIGINALS_DIR: &str = "files";
const CACHE_DIR: &str = "cache";

pub struct Storage {
    root: PathBuf,
}

impl Storage {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn original_path(&self, file: &str) -> PathBuf {
        self.root.join(ORIGINALS_DIR).join(file)
    }

    pub fn cached_path(&self, filter: &str, file: &str) -> PathBuf {
        self.root.join(CACHE_DIR).join(filter).join(file)
    }

    /// Enregistre un nouveau fichier sous un nom unique, à la prochaine place
    /// libre de `files/` (voir `sharding`). Renvoie son chemin relatif (« file »).
    pub fn store(&self, original_name: &str, extension: &str, bytes: &[u8]) -> io::Result<String> {
        let mut reserved =
            sharding::reserve(&self.root.join(ORIGINALS_DIR), || unique_name(original_name, extension))?;
        if let Err(error) = reserved.file.write_all(bytes) {
            let _ = fs::remove_file(&reserved.path);
            return Err(error);
        }
        Ok(reserved.relative)
    }

    /// Écrit le résultat d'un filtre. Atomique (fichier temporaire puis
    /// `rename`) : une lecture simultanée ne voit jamais un fichier à moitié écrit.
    pub fn write_cached(&self, filter: &str, file: &str, bytes: &[u8]) -> io::Result<()> {
        let path = self.cached_path(filter, file);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let temporary = path.with_extension(format!("tmp-{}", fastrand::u32(..)));
        fs::write(&temporary, bytes)?;
        fs::rename(&temporary, &path).inspect_err(|_| {
            let _ = fs::remove_file(&temporary);
        })
    }

    /// Supprime un original et ses résultats de filtres. Un fichier déjà
    /// absent n'est pas une erreur.
    pub fn remove(&self, file: &str, filters: impl IntoIterator<Item = &'static str>) -> io::Result<()> {
        if !is_safe_relative_path(file) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, format!("chemin invalide : {file:?}")));
        }
        let paths = std::iter::once(self.original_path(file)).chain(filters.into_iter().map(|f| self.cached_path(f, file)));
        for path in paths {
            match fs::remove_file(path) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
        Ok(())
    }
}

/// Nom de dossier ou de fichier sûr : minuscules, chiffres, `-`, `_` (pas de `..`, de `/`…)
fn is_safe_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

/// Chemin relatif sûr (venu d'une URL ou de la base) : segments sûrs, et un
/// nom de fichier avec une seule extension. Interdit `..`, les chemins
/// absolus, les fichiers cachés, les encodages `%…`.
pub fn is_safe_relative_path(file: &str) -> bool {
    let mut segments = file.split('/').peekable();
    while let Some(segment) = segments.next() {
        let is_last = segments.peek().is_none();
        let valid = if is_last {
            matches!(segment.split_once('.'), Some((stem, extension))
                if is_safe_segment(stem) && !extension.is_empty() && extension.bytes().all(|b| b.is_ascii_lowercase()))
        } else {
            is_safe_segment(segment)
        };
        if !valid {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_path_validation() {
        assert!(is_safe_relative_path("dir_1/dir_4/dir_17/creme-k3x9a2bq.webp"));
        assert!(!is_safe_relative_path("../etc/passwd"));
        assert!(!is_safe_relative_path("a/../../b.webp"));
        assert!(!is_safe_relative_path("/abs/a.webp"));
        assert!(!is_safe_relative_path("a/.hidden.webp"));
        assert!(!is_safe_relative_path("a/b%2e.webp"));
        assert!(!is_safe_relative_path("a/b.lock.webp"));
        assert!(!is_safe_relative_path("dir_1/.sequence"));
        assert!(!is_safe_relative_path("a/b"));
        assert!(!is_safe_relative_path(""));
    }

    fn storage() -> Storage {
        Storage::new(std::env::temp_dir().join(format!("media-storage-{}", fastrand::u64(..))))
    }

    #[test]
    fn stored_file_gets_a_unique_sharded_name() {
        let storage = storage();
        let first = storage.store("Crème.JPG", "webp", b"un").unwrap();
        let second = storage.store("Crème.JPG", "webp", b"deux").unwrap();
        assert!(first.starts_with("dir_1/dir_1/dir_1/creme-") && first.ends_with(".webp"), "{first}");
        assert_ne!(first, second);
        assert!(is_safe_relative_path(&first));
        assert_eq!(fs::read(storage.original_path(&first)).unwrap(), b"un");
        assert_eq!(fs::read(storage.original_path(&second)).unwrap(), b"deux");
        fs::remove_dir_all(storage.root()).unwrap();
    }

    #[test]
    fn cached_files_mirror_the_originals_tree() {
        let storage = storage();
        storage.write_cached("product_card", "dir_1/dir_1/dir_1/a-12345678.webp", b"vignette").unwrap();
        let path = storage.root().join("cache/product_card/dir_1/dir_1/dir_1/a-12345678.webp");
        assert_eq!(fs::read(&path).unwrap(), b"vignette");
        // Réécriture (atomique) : aucun fichier temporaire ne reste
        storage.write_cached("product_card", "dir_1/dir_1/dir_1/a-12345678.webp", b"v2").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"v2");
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
        fs::remove_dir_all(storage.root()).unwrap();
    }

    #[test]
    fn remove_deletes_the_original_and_its_filters() {
        let storage = storage();
        let file = storage.store("a.png", "webp", b"original").unwrap();
        storage.write_cached("product_card", &file, b"vignette").unwrap();
        storage.remove(&file, ["product_card", "jamais_genere"]).unwrap();
        assert!(!storage.original_path(&file).exists());
        assert!(!storage.cached_path("product_card", &file).exists());
        // Déjà supprimé : pas une erreur
        storage.remove(&file, ["product_card"]).unwrap();
        fs::remove_dir_all(storage.root()).unwrap();
    }

    #[test]
    fn remove_refuses_paths_outside_the_root() {
        let storage = storage();
        let error = storage.remove("../../etc/passwd", []).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }
}
