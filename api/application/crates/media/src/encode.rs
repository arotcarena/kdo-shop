//! Image → WebP avec perte (libwebp), sous une taille maximale en octets.
//!
//! On encode d'abord en qualité 80 (suffisant pour la grande majorité des
//! photos). Si le fichier dépasse la limite, on cherche par dichotomie la
//! meilleure qualité qui tient dessous : 6 encodages au plus au total.

use image::DynamicImage;
use webp::{Encoder, WebPConfig};

use super::MediaError;

const START_QUALITY: f32 = 80.0;
const MIN_QUALITY: f32 = 5.0;
/// Encodages supplémentaires au plus, après le premier
const MAX_SEARCH_STEPS: usize = 5;

pub fn encode_webp(image: &DynamicImage, max_bytes: usize) -> Result<Vec<u8>, MediaError> {
    let encoder = match image {
        DynamicImage::ImageRgb8(rgb) => Encoder::from_rgb(rgb.as_raw(), rgb.width(), rgb.height()),
        DynamicImage::ImageRgba8(rgba) => Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height()),
        _ => return Err(MediaError::Encode("l'image doit être en RGB ou RGBA 8 bits".into())),
    };
    let encode = |quality: f32| -> Result<Vec<u8>, MediaError> {
        let mut config = WebPConfig::new().map_err(|_| MediaError::Encode("configuration libwebp".into()))?;
        config.quality = quality;
        // Méthode 4 (sur 0-6) : le réglage par défaut de libwebp, bon
        // compromis entre la taille du fichier et le temps d'encodage
        config.method = 4;
        config.alpha_compression = 1;
        encoder
            .encode_advanced(&config)
            .map(|webp| webp.to_vec())
            .map_err(|error| MediaError::Encode(format!("{error:?}")))
    };

    let first = encode(START_QUALITY)?;
    if first.len() <= max_bytes {
        return Ok(first);
    }

    // Dichotomie sur [MIN_QUALITY, START_QUALITY[ : on garde le meilleur
    // résultat sous la limite
    let (mut low, mut high) = (MIN_QUALITY, START_QUALITY);
    let mut best = None;
    for _ in 0..MAX_SEARCH_STEPS {
        let quality = ((low + high) / 2.0).round();
        let webp = encode(quality)?;
        if webp.len() <= max_bytes {
            best = Some(webp);
            low = quality;
        } else {
            high = quality;
        }
        if high - low <= 1.0 {
            break;
        }
    }
    if let Some(webp) = best {
        return Ok(webp);
    }
    let webp = encode(MIN_QUALITY)?;
    if webp.len() <= max_bytes {
        Ok(webp)
    } else {
        Err(MediaError::Encode(format!("plus de {max_bytes} octets même en qualité minimale")))
    }
}

#[cfg(test)]
mod tests {
    use image::RgbImage;

    use super::*;

    fn noise(size: u32) -> DynamicImage {
        let mut rng = fastrand::Rng::with_seed(7);
        DynamicImage::ImageRgb8(RgbImage::from_fn(size, size, |_, _| image::Rgb([rng.u8(..), rng.u8(..), rng.u8(..)])))
    }

    #[test]
    fn simple_image_is_encoded_in_one_pass() {
        let webp = encode_webp(&DynamicImage::new_rgb8(500, 500), 100_000).unwrap();
        assert_eq!(&webp[..4], b"RIFF");
        assert_eq!(&webp[8..12], b"WEBP");
    }

    #[test]
    fn quality_is_lowered_to_fit_under_the_limit() {
        let image = noise(600);
        let unconstrained = encode_webp(&image, usize::MAX).unwrap();
        let limit = unconstrained.len() / 2;
        let constrained = encode_webp(&image, limit).unwrap();
        assert!(constrained.len() <= limit, "{} > {limit}", constrained.len());
    }

    #[test]
    fn impossible_limit_is_an_error() {
        assert!(matches!(encode_webp(&noise(300), 100), Err(MediaError::Encode(_))));
    }

    #[test]
    fn only_8_bit_rgb_or_rgba_is_accepted() {
        let gray = DynamicImage::new_luma8(10, 10);
        assert!(matches!(encode_webp(&gray, 100_000), Err(MediaError::Encode(_))));
    }
}
