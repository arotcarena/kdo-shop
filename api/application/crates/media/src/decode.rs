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

#[cfg(test)]
mod tests {
    use image::{ImageBuffer, Luma, LumaA, Rgb};

    use super::*;

    #[test]
    fn every_color_type_is_converted_to_8_bits_rgb_or_rgba() {
        let gray16 = DynamicImage::ImageLuma16(ImageBuffer::<Luma<u16>, _>::new(4, 4));
        assert!(matches!(to_8_bits(gray16), DynamicImage::ImageRgb8(_)));
        let gray_alpha = DynamicImage::ImageLumaA8(ImageBuffer::<LumaA<u8>, _>::new(4, 4));
        assert!(matches!(to_8_bits(gray_alpha), DynamicImage::ImageRgba8(_)));
        let rgb16 = DynamicImage::ImageRgb16(ImageBuffer::<Rgb<u16>, _>::new(4, 4));
        assert!(matches!(to_8_bits(rgb16), DynamicImage::ImageRgb8(_)));
        let rgba = DynamicImage::new_rgba8(4, 4);
        assert!(matches!(to_8_bits(rgba), DynamicImage::ImageRgba8(_)));
    }

    #[test]
    fn a_16_bit_png_is_decoded_to_8_bits() {
        let mut bytes = Vec::new();
        DynamicImage::ImageRgb16(ImageBuffer::<Rgb<u16>, _>::new(8, 8))
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .unwrap();
        assert!(matches!(decode(&bytes).unwrap(), DynamicImage::ImageRgb8(_)));
    }

    #[test]
    fn oversized_dimensions_are_refused_before_decoding() {
        // En-tête PNG annonçant 20 000 × 20 000 px (un « bombe » de décompression)
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend_from_slice(&20_000u32.to_be_bytes());
        png.extend_from_slice(&20_000u32.to_be_bytes());
        png.extend_from_slice(&[8, 2, 0, 0, 0]);
        // CRC de l'IHDR (le décodeur le vérifie)
        let crc = crc32(&png[12..]);
        png.extend_from_slice(&crc.to_be_bytes());
        assert!(matches!(decode(&png), Err(MediaError::TooLarge)));
    }

    fn crc32(bytes: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for &byte in bytes {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                crc = if crc & 1 == 1 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
            }
        }
        !crc
    }
}
