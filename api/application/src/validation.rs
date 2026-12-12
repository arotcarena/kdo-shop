//! Outils de validation communs aux formulaires de l'admin
//! (≈ contraintes Symfony Validator, écrites à la main).

use serde::{Deserialize, Deserializer};

use crate::error::Violation;

/// Longueur max des champs texte courts (désignation, slug, meta title…)
pub const SHORT_TEXT_MAX: usize = 255;
/// Longueur max des champs texte longs (descriptions)
pub const LONG_TEXT_MAX: usize = 20_000;

/// "Bougies parfumées d'été" → "bougies-parfumees-d-ete"
pub fn slugify(text: &str) -> String {
    let mut slug = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        let c = match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ý' | 'ÿ' => 'y',
            'œ' => {
                slug.push_str("oe");
                continue;
            }
            'æ' => {
                slug.push_str("ae");
                continue;
            }
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            slug.push(c);
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    slug.truncate(SHORT_TEXT_MAX - 10);
    if slug.is_empty() { "sans-titre".into() } else { slug }
}

/// Minuscules, chiffres et tirets simples : "bougie-parfumee-2"
pub fn is_valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= SHORT_TEXT_MAX
        && !slug.starts_with('-')
        && !slug.ends_with('-')
        && !slug.contains("--")
        && slug.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Accumule les violations d'un formulaire, puis renvoie une 422 s'il y en a.
#[derive(Default)]
pub struct Violations(pub Vec<Violation>);

impl Violations {
    pub fn add(&mut self, field: &'static str, message: &str) {
        self.0.push(Violation::new(field, message));
    }

    /// Texte obligatoire (après trim) et de longueur bornée
    pub fn required(&mut self, field: &'static str, value: Option<&str>, max: usize) {
        if let Some(value) = value {
            if value.trim().is_empty() {
                self.add(field, "Ce champ est obligatoire.");
            } else {
                self.max_len(field, Some(value), max);
            }
        }
    }

    /// Texte facultatif, de longueur bornée
    pub fn max_len(&mut self, field: &'static str, value: Option<&str>, max: usize) {
        if let Some(value) = value
            && value.chars().count() > max
        {
            self.0.push(Violation::new(field, format!("{max} caractères maximum.")));
        }
    }

    pub fn slug(&mut self, field: &'static str, value: Option<&str>) {
        if let Some(value) = value
            && !is_valid_slug(value)
        {
            self.add(field, "Uniquement des minuscules sans accent, des chiffres et des tirets.");
        }
    }

    pub fn into_result(self) -> Result<(), crate::error::AppError> {
        if self.0.is_empty() { Ok(()) } else { Err(crate::error::AppError::Validation(self.0)) }
    }
}

/// Pour les PATCH : distingue un champ absent (`None` : on n'y touche pas)
/// d'un champ envoyé à `null` (`Some(None)` : on le vide).
/// À utiliser avec `#[serde(default, deserialize_with = "nullable")]`.
pub fn nullable<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}
