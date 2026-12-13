//! Enchaînement du traitement d'une image, en synchrone (à lancer hors des
//! threads async : voir `service`).

use image::DynamicImage;

use super::{Filter, MediaError, Size, decode, encode::encode_webp, resize::cover};

/// Octets (JPEG, PNG, WebP) → image décodée, en RGB ou RGBA 8 bits
pub fn load(bytes: &[u8]) -> Result<DynamicImage, MediaError> {
    decode::decode(bytes)
}

/// Image fournie directement (import, fixtures) → RGB ou RGBA 8 bits
pub fn normalize(image: DynamicImage) -> DynamicImage {
    decode::to_8_bits(image)
}

/// Résultat du traitement : le WebP au format demandé et ceux des filtres
pub struct Processed {
    pub webp: Vec<u8>,
    pub filtered: Vec<(&'static str, Vec<u8>)>,
}

/// Image → format exact `size` → WebP de `max_bytes` au plus.
/// Les filtres partent de l'image déjà redimensionnée, **avant** compression :
/// pas de double perte de qualité, et moins de pixels à traiter.
pub fn process(image: &DynamicImage, size: Size, max_bytes: usize, filters: &[Filter]) -> Result<Processed, MediaError> {
    let resized = cover(image, size)?;
    let webp = encode_webp(&resized, max_bytes)?;
    let filtered = filters
        .iter()
        .map(|filter| Ok((filter.name, encode_webp(&*cover(&resized, filter.size)?, max_bytes)?)))
        .collect::<Result<_, MediaError>>()?;
    Ok(Processed { webp, filtered })
}

/// Original déjà enregistré → résultat d'un filtre (génération à la demande)
pub fn filter(bytes: &[u8], filter: Filter, max_bytes: usize) -> Result<Vec<u8>, MediaError> {
    encode_webp(&*cover(&load(bytes)?, filter.size)?, max_bytes)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use image::{ImageFormat, RgbImage, RgbaImage};

    use super::*;

    const MAX: usize = 100_000;

    /// Bruit aléatoire : le pire cas pour la compression
    fn noise(width: u32, height: u32) -> DynamicImage {
        let mut rng = fastrand::Rng::with_seed(42);
        DynamicImage::ImageRgb8(RgbImage::from_fn(width, height, |_, _| image::Rgb([rng.u8(..), rng.u8(..), rng.u8(..)])))
    }

    fn encoded(image: &DynamicImage, format: ImageFormat) -> Vec<u8> {
        let mut bytes = Vec::new();
        image.write_to(&mut Cursor::new(&mut bytes), format).unwrap();
        bytes
    }

    fn dimensions(webp: &[u8]) -> (u32, u32) {
        let image = image::load_from_memory_with_format(webp, ImageFormat::WebP).unwrap();
        (image.width(), image.height())
    }

    #[test]
    fn worst_case_photo_stays_under_the_limit() {
        let jpeg = encoded(&noise(4000, 3000), ImageFormat::Jpeg);
        let start = std::time::Instant::now();
        let image = load(&jpeg).unwrap();
        let card = Filter::new("card", 250, 250);
        let processed = process(&image, Size::new(1200, 1200), MAX, &[card]).unwrap();
        println!("bruit 4000×3000 → 1200² : {} octets en {:?}", processed.webp.len(), start.elapsed());

        assert!(processed.webp.len() <= MAX, "{}", processed.webp.len());
        assert_eq!(dimensions(&processed.webp), (1200, 1200));
        let (_, card_webp) = &processed.filtered[0];
        assert!(card_webp.len() <= MAX);
        assert_eq!(dimensions(card_webp), (250, 250));
    }

    #[test]
    fn rectangle_cover_and_transparency() {
        let png = encoded(&DynamicImage::ImageRgba8(RgbaImage::from_pixel(800, 800, image::Rgba([10, 200, 30, 128]))), ImageFormat::Png);
        let processed = process(&load(&png).unwrap(), Size::new(1200, 675), MAX, &[]).unwrap();
        assert_eq!(dimensions(&processed.webp), (1200, 675));
        let decoded = image::load_from_memory(&processed.webp).unwrap();
        assert!(decoded.color().has_alpha());
    }

    #[test]
    fn only_jpeg_png_and_webp_are_accepted() {
        let gif = encoded(&noise(10, 10), ImageFormat::Gif);
        assert!(matches!(load(&gif), Err(MediaError::UnsupportedFormat)));
        assert!(matches!(load(b"%PDF-1.7 pas une image"), Err(MediaError::UnsupportedFormat)));
        let mut truncated = encoded(&noise(100, 100), ImageFormat::Png);
        truncated.truncate(200);
        assert!(matches!(load(&truncated), Err(MediaError::InvalidImage(_))));
        let webp = process(&noise(300, 300), Size::new(250, 250), MAX, &[]).unwrap().webp;
        assert!(load(&webp).is_ok());
    }
}
