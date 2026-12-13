//! Configuration de l'application : valeurs fixes, versionnées avec le code
//! (≈ les fichiers `config/*.yaml` de Symfony).
//!
//! Ce qui change d'un environnement à l'autre (secrets, URLs, niveau de
//! logs…) reste dans le `.env` ; ce qui est identique partout est ici,
//! vérifié à la compilation.

/// Dossier des fichiers uploadés (photos…) et de leurs vignettes, dans le
/// conteneur. Toujours ce chemin, en dev comme en prod : seul le dossier de
/// l'hôte monté dessus change (`./media` à la racine du projet en dev, voir
/// compose.yaml).
pub const MEDIA_DIR: &str = "/app/media";
