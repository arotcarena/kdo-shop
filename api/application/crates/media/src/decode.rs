//! Octets → image. Seuls JPEG, PNG et WebP sont acceptés, reconnus à leur
//! contenu (octets magiques) : l'extension et le Content-Type envoyés par le
//! client ne sont pas fiables.

use std::io::Cursor;

use image::{DynamicImage, ImageDecoder, ImageError, ImageFormat, ImageReader, Limits, metadata::Orientation};

use super::MediaError;

const ACCEPTED_FORMATS: [ImageFormat; 3] = [ImageFormat::Jpeg, ImageFormat::Png, ImageFormat::WebP];

/// Au-delà, l'image est refusée avant d'être décodée (une « bombe » de
/// décompression pèse quelques Ko mais occuperait des Go une fois décodée)
const MAX_DIMENSION: u32 = 12_000;
const MAX_DECODED_BYTES: u64 = 600 * 1024 * 1024;

pub fn decode(bytes: &[u8]) -> Result<DynamicImage, MediaError> {
    let format = image::guess_format(bytes).map_err(|_| MediaError::UnsupportedFormat)?;
    if !ACCEPTED_FORMATS.contains(&format) {
        return Err(MediaError::UnsupportedFormat);
    }

    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_DIMENSION);
    limits.max_image_height = Some(MAX_DIMENSION);
    limits.max_alloc = Some(MAX_DECODED_BYTES);

    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(map_error)?;
    // Photos de téléphone : l'orientation est souvent dans l'EXIF, pas dans les pixels
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut image = DynamicImage::from_decoder(decoder).map_err(map_error)?;
    image.apply_orientation(orientation);
    Ok(to_8_bits(image))
}

/// RGB ou RGBA 8 bits : ce que savent encoder libwebp et redimensionner
/// fast_image_resize sans conversion (un PNG peut être en 16 bits, en niveaux de gris…)
pub(super) fn to_8_bits(image: DynamicImage) -> DynamicImage {
    match image {
        DynamicImage::ImageRgb8(_) | DynamicImage::ImageRgba8(_) => image,
        image if image.color().has_alpha() => DynamicImage::ImageRgba8(image.into_rgba8()),
        image => DynamicImage::ImageRgb8(image.into_rgb8()),
    }
}

fn map_error(error: ImageError) -> MediaError {
    match error {
        ImageError::Limits(_) => MediaError::TooLarge,
        ImageError::Unsupported(_) => MediaError::UnsupportedFormat,
        error => MediaError::InvalidImage(error),
    }
}
