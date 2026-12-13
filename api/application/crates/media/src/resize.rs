//! Redimensionnement « cover » (comme `object-fit: cover` / le mode
//! `outbound` de Liip) : l'image remplit exactement le format demandé,
//! l'excédent est rogné au centre. Ni déformation, ni bandes.
//!
//! fast_image_resize : convolution Lanczos3 en SIMD (AVX2, SSE4.1, NEON),
//! plusieurs fois plus rapide que le redimensionnement de la crate `image`.

use std::borrow::Cow;

use fast_image_resize::{ResizeOptions, Resizer};
use image::DynamicImage;

use super::MediaError;

/// Format cible, en pixels
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

impl Size {
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }
}

/// `image` doit être en RGB ou RGBA 8 bits (voir `decode`).
/// Sans copie si l'image a déjà le bon format.
pub fn cover(image: &DynamicImage, size: Size) -> Result<Cow<'_, DynamicImage>, MediaError> {
    if image.width() == size.width && image.height() == size.height {
        return Ok(Cow::Borrowed(image));
    }
    let mut resized = DynamicImage::new(size.width, size.height, image.color());
    Resizer::new()
        // Rognage centré au ratio de la destination, puis redimensionnement
        .resize(image, &mut resized, &ResizeOptions::new().fit_into_destination(None))
        .map_err(|error| MediaError::Encode(format!("redimensionnement : {error}")))?;
    Ok(Cow::Owned(resized))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_size_is_not_copied() {
        let image = DynamicImage::new_rgb8(250, 250);
        assert!(matches!(cover(&image, Size::new(250, 250)).unwrap(), Cow::Borrowed(_)));
    }

    #[test]
    fn fills_the_exact_format_whatever_the_ratio() {
        for (width, height) in [(4000, 3000), (300, 900), (100, 100)] {
            let image = DynamicImage::new_rgba8(width, height);
            let resized = cover(&image, Size::new(1200, 675)).unwrap();
            assert_eq!((resized.width(), resized.height()), (1200, 675), "{width}×{height}");
            assert_eq!(resized.color(), image.color());
        }
    }
}
