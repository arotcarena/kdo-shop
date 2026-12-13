//! Nom de fichier unique : le nom d'origine passé par `slugify`, suivi de
//! caractères aléatoires (≈ SmartUniqueNamer de Vich).
//!
//! `IMG_2034.JPG` → `img-2034-k3x9a2bq.webp`
//!
//! 36^8 ≈ 2,8 × 10^12 suffixes possibles : une collision est très improbable,
//! et de toute façon détectée (fichier créé en exclusif, voir `partition`).

use std::path::Path;

const SUFFIX_LEN: usize = 8;
const SUFFIX_CHARS: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
/// Longueur max de la partie lisible du nom
const STEM_MAX_LEN: usize = 60;

pub fn unique_name(original_name: &str, extension: &str) -> String {
    let stem = Path::new(original_name).file_stem().and_then(|stem| stem.to_str()).unwrap_or("");
    let stem = sanitize(stem);
    let stem = if stem.is_empty() { "image" } else { &stem };

    let suffix: String = (0..SUFFIX_LEN)
        .map(|_| SUFFIX_CHARS[fastrand::usize(..SUFFIX_CHARS.len())] as char)
        .collect();
    format!("{stem}-{suffix}.{extension}")
}

/// "Crème (2)" → "creme-2" : minuscules ASCII, chiffres et tirets simples
fn sanitize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        let folded = match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => "a",
            'æ' => "ae",
            'ç' => "c",
            'è' | 'é' | 'ê' | 'ë' => "e",
            'ì' | 'í' | 'î' | 'ï' => "i",
            'ñ' => "n",
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' => "o",
            'œ' => "oe",
            'ù' | 'ú' | 'û' | 'ü' => "u",
            'ý' | 'ÿ' => "y",
            c if c.is_ascii_alphanumeric() => {
                out.push(c);
                continue;
            }
            _ => "-",
        };
        if folded == "-" {
            if !out.is_empty() && !out.ends_with('-') {
                out.push('-');
            }
        } else {
            out.push_str(folded);
        }
        if out.len() >= STEM_MAX_LEN {
            break;
        }
    }
    out.truncate(STEM_MAX_LEN);
    out.trim_end_matches('-').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_original_name_and_adds_a_suffix() {
        let name = unique_name("Crème hydratante (2).JPG", "webp");
        assert!(name.starts_with("creme-hydratante-2-"), "{name}");
        assert!(name.ends_with(".webp"));
        assert_eq!(name.len(), "creme-hydratante-2-".len() + SUFFIX_LEN + ".webp".len());
    }

    #[test]
    fn falls_back_to_image_without_usable_name() {
        assert!(unique_name("___.png", "webp").starts_with("image-"));
        assert!(unique_name("", "webp").starts_with("image-"));
    }

    #[test]
    fn two_names_differ() {
        assert_ne!(unique_name("a.jpg", "webp"), unique_name("a.jpg", "webp"));
    }
}
