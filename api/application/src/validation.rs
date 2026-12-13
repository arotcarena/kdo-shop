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

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;

    #[test]
    fn slugify_folds_accents_and_separators() {
        assert_eq!(slugify("Bougies parfumées d'été"), "bougies-parfumees-d-ete");
        assert_eq!(slugify("  Œuvre & Cæsar  "), "oeuvre-caesar");
        assert_eq!(slugify("Crème -- (2)"), "creme-2");
        assert_eq!(slugify("ÀÉÎÕÜÝ ñ ç"), "aeiouy-n-c");
    }

    #[test]
    fn slugify_never_returns_an_empty_or_invalid_slug() {
        assert_eq!(slugify(""), "sans-titre");
        assert_eq!(slugify("!!! ???"), "sans-titre");
        for text in ["Bougie", "---a---", "Été 2026 !", "日本語 tea"] {
            let slug = slugify(text);
            assert!(is_valid_slug(&slug), "{text:?} → {slug:?}");
        }
    }

    #[test]
    fn slugify_leaves_room_for_a_suffix() {
        let slug = slugify(&"a".repeat(1_000));
        // Le slug d'un doublon reçoit un suffixe : il doit rester valide
        assert_eq!(slug.len(), SHORT_TEXT_MAX - 10);
        assert!(is_valid_slug(&format!("{slug}-123456")));
    }

    #[test]
    fn slug_validation() {
        assert!(is_valid_slug("bougie-parfumee-2"));
        assert!(is_valid_slug("a"));
        for invalid in ["", "-a", "a-", "a--b", "Bougie", "bougie parfumée", "a_b", "é"] {
            assert!(!is_valid_slug(invalid), "{invalid:?}");
        }
        assert!(!is_valid_slug(&"a".repeat(SHORT_TEXT_MAX + 1)));
    }

    fn fields(violations: &Violations) -> Vec<(&str, &str)> {
        violations.0.iter().map(|v| (v.field, v.message.as_str())).collect()
    }

    #[test]
    fn required_ignores_absent_fields_and_rejects_blank_ones() {
        let mut violations = Violations::default();
        violations.required("designation", None, 10);
        violations.required("slug", Some("ok"), 10);
        assert!(violations.0.is_empty());

        violations.required("designation", Some("   "), 10);
        violations.required("metaTitle", Some("onze caract"), 10);
        assert_eq!(
            fields(&violations),
            [("designation", "Ce champ est obligatoire."), ("metaTitle", "10 caractères maximum.")]
        );
    }

    #[test]
    fn max_len_counts_characters_not_bytes() {
        let mut violations = Violations::default();
        // 5 caractères, 10 octets
        violations.max_len("alt", Some("ééééé"), 5);
        assert!(violations.0.is_empty());
        violations.max_len("alt", Some("éééééé"), 5);
        assert_eq!(fields(&violations), [("alt", "5 caractères maximum.")]);
    }

    #[test]
    fn slug_violation() {
        let mut violations = Violations::default();
        violations.slug("slug", None);
        violations.slug("slug", Some("valide"));
        assert!(violations.0.is_empty());
        violations.slug("slug", Some("Pas Valide"));
        assert_eq!(violations.0.len(), 1);
        assert_eq!(violations.0[0].field, "slug");
    }

    #[test]
    fn into_result_is_an_error_only_with_violations() {
        assert!(Violations::default().into_result().is_ok());
        let mut violations = Violations::default();
        violations.add("designation", "Ce champ est obligatoire.");
        assert!(matches!(violations.into_result(), Err(crate::error::AppError::Validation(v)) if v.len() == 1));
    }

    #[derive(Deserialize)]
    struct Patch {
        #[serde(default, deserialize_with = "nullable")]
        discount: Option<Option<i32>>,
    }

    #[test]
    fn nullable_distinguishes_absent_from_null() {
        let parse = |json: &str| serde_json::from_str::<Patch>(json).unwrap().discount;
        assert_eq!(parse("{}"), None);
        assert_eq!(parse(r#"{"discount": null}"#), Some(None));
        assert_eq!(parse(r#"{"discount": 990}"#), Some(Some(990)));
    }
}
