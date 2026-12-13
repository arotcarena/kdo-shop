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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_file_problems_are_client_errors() {
        assert!(MediaError::UnsupportedFormat.is_client_error());
        assert!(MediaError::TooLarge.is_client_error());
        let invalid = image::ImageError::IoError(std::io::Error::other("tronqué"));
        assert!(MediaError::InvalidImage(invalid).is_client_error());
        assert!(!MediaError::Encode("x".into()).is_client_error());
        assert!(!MediaError::Io(std::io::Error::other("disque plein")).is_client_error());
    }

    #[test]
    fn io_errors_convert_and_messages_are_readable() {
        let error = MediaError::from(std::io::Error::other("disque plein"));
        assert_eq!(error.to_string(), "erreur d'écriture : disque plein");
        assert_eq!(MediaError::UnsupportedFormat.to_string(), "format non accepté (JPEG, PNG ou WebP uniquement)");
    }
}
