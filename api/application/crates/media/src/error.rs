use std::fmt;

#[derive(Debug)]
pub enum MediaError {
    /// Ni JPEG, ni PNG, ni WebP
    UnsupportedFormat,
    /// Format accepté mais fichier illisible (tronqué, corrompu…)
    InvalidImage(image::ImageError),
    /// Dimensions au-delà des limites (protection contre les « bombes » de décompression)
    TooLarge,
    /// Impossible de descendre sous la taille maximale, même en qualité minimale
    Encode(String),
    Io(std::io::Error),
}

impl fmt::Display for MediaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MediaError::UnsupportedFormat => write!(f, "format non accepté (JPEG, PNG ou WebP uniquement)"),
            MediaError::InvalidImage(error) => write!(f, "image illisible : {error}"),
            MediaError::TooLarge => write!(f, "image trop grande"),
            MediaError::Encode(message) => write!(f, "encodage WebP impossible : {message}"),
            MediaError::Io(error) => write!(f, "erreur d'écriture : {error}"),
        }
    }
}

impl std::error::Error for MediaError {}

impl From<std::io::Error> for MediaError {
    fn from(error: std::io::Error) -> Self {
        MediaError::Io(error)
    }
}

impl MediaError {
    /// Erreur due au fichier envoyé (→ 422), et non au serveur (→ 500)
    pub fn is_client_error(&self) -> bool {
        matches!(self, MediaError::UnsupportedFormat | MediaError::InvalidImage(_) | MediaError::TooLarge)
    }
}
