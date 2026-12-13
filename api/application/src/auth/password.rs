//! Hash et vérification des mots de passe (argon2id).
//!
//! argon2 est volontairement lent et gourmand en mémoire (c'est ce qui le rend
//! résistant au brute force) : ~quelques dizaines de ms par calcul. On le fait
//! tourner dans `spawn_blocking`, sur un thread dédié, pour ne jamais bloquer
//! les threads async qui servent les autres requêtes pendant ce temps.

use std::sync::LazyLock;

use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};

use crate::error::AppError;

/// Hash d'un mot de passe quelconque, calculé une fois. Quand l'email est
/// inconnu, on vérifie quand même le mot de passe contre ce hash : la réponse
/// prend le même temps que pour un email existant, ce qui empêche de deviner
/// quels emails ont un compte en mesurant le temps de réponse.
static DUMMY_HASH: LazyLock<String> = LazyLock::new(|| {
    Argon2::default()
        .hash_password(b"dummy-password-for-constant-time")
        .expect("hash factice")
        .to_string()
});

/// Hash au format PHC (`$argon2id$v=19$…`), sel aléatoire inclus.
/// Servira à la création d'utilisateurs et au changement de mot de passe.
#[allow(dead_code)]
pub async fn hash(password: String) -> Result<String, AppError> {
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|hash| hash.to_string())
            .map_err(|_| AppError::Internal("hash du mot de passe"))
    })
    .await
    .map_err(|_| AppError::Internal("hash du mot de passe"))?
}

/// Vérifie `password` contre `hash` (PHC). `hash = None` (email inconnu) :
/// calcul sur le hash factice, puis `false`.
pub async fn verify(password: String, hash: Option<String>) -> Result<bool, AppError> {
    tokio::task::spawn_blocking(move || {
        let known = hash.is_some();
        let phc = hash.unwrap_or_else(|| DUMMY_HASH.clone());
        let parsed = PasswordHash::new(&phc).map_err(|_| AppError::Internal("hash en base illisible"))?;
        let matches = Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok();
        Ok(known && matches)
    })
    .await
    .map_err(|_| AppError::Internal("vérification du mot de passe"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn hash_then_verify() {
        let hash = hash("correct horse".into()).await.unwrap();
        assert!(hash.starts_with("$argon2id$"));
        assert!(verify("correct horse".into(), Some(hash.clone())).await.unwrap());
        assert!(!verify("Correct horse".into(), Some(hash)).await.unwrap());
    }

    #[tokio::test]
    async fn each_hash_has_its_own_salt() {
        assert_ne!(hash("same".into()).await.unwrap(), hash("same".into()).await.unwrap());
    }

    #[tokio::test]
    async fn unknown_user_never_matches() {
        // Même le mot de passe du hash factice ne doit pas ouvrir de session
        assert!(!verify("dummy-password-for-constant-time".into(), None).await.unwrap());
        assert!(!verify("password".into(), None).await.unwrap());
    }

    #[tokio::test]
    async fn unreadable_stored_hash_is_an_internal_error() {
        assert!(matches!(verify("password".into(), Some("pas-un-hash".into())).await, Err(AppError::Internal(_))));
    }
}
