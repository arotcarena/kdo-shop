//! Tokens JWT (HS256), sans état côté serveur.
//!
//! Vérifier un token ne demande qu'un calcul HMAC en mémoire : aucune requête
//! SQL par appel authentifié. Le token contient l'id, l'email et les rôles,
//! que le front lit aussi (sans pouvoir les modifier : la signature casserait).

use std::time::{SystemTime, UNIX_EPOCH};

use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::AppError;

/// Durée de validité d'un token. Pas de refresh token pour l'instant :
/// passé ce délai, l'admin se reconnecte.
const TOKEN_TTL_SECONDS: u64 = 8 * 60 * 60;

#[derive(Serialize, Deserialize)]
pub struct Claims {
    /// Id de l'utilisateur
    pub sub: Uuid,
    pub email: String,
    pub roles: Vec<String>,
    /// Date d'émission (secondes Unix)
    pub iat: u64,
    /// Date d'expiration (secondes Unix)
    pub exp: u64,
}

impl Claims {
    pub fn has_role(&self, role: &str) -> bool {
        self.roles.iter().any(|r| r == role)
    }
}

/// Clés de signature, construites une fois au démarrage depuis JWT_SECRET.
pub struct JwtKeys {
    encoding: EncodingKey,
    decoding: DecodingKey,
    validation: Validation,
}

impl JwtKeys {
    pub fn from_secret(secret: &str) -> Self {
        assert!(secret.len() >= 32, "JWT_SECRET doit faire au moins 32 caractères");
        let mut validation = Validation::new(Algorithm::HS256);
        validation.leeway = 0;
        Self {
            encoding: EncodingKey::from_secret(secret.as_bytes()).expect("JWT_SECRET invalide"),
            decoding: DecodingKey::from_secret(secret.as_bytes()).expect("JWT_SECRET invalide"),
            validation,
        }
    }

    pub fn issue(&self, id: Uuid, email: String, roles: Vec<String>) -> Result<String, AppError> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| AppError::Internal("horloge système"))?
            .as_secs();
        let claims = Claims { sub: id, email, roles, iat: now, exp: now + TOKEN_TTL_SECONDS };
        encode(&Header::new(Algorithm::HS256), &claims, &self.encoding)
            .map_err(|_| AppError::Internal("signature du token"))
    }

    /// Signature et expiration vérifiées ; sinon 401.
    pub fn verify(&self, token: &str) -> Result<Claims, AppError> {
        decode::<Claims>(token, &self.decoding, &self.validation)
            .map(|data| data.claims)
            .map_err(|_| AppError::Unauthorized)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "secret-des-tests-unitaires-0123456789";

    fn keys() -> JwtKeys {
        JwtKeys::from_secret(SECRET)
    }

    fn now() -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
    }

    /// Token signé à la main, avec une expiration choisie
    fn token_expiring_at(exp: u64) -> String {
        let claims = Claims { sub: Uuid::now_v7(), email: "a@b.c".into(), roles: vec![], iat: exp - 10, exp };
        encode(&Header::new(Algorithm::HS256), &claims, &EncodingKey::from_secret(SECRET.as_bytes()).unwrap()).unwrap()
    }

    #[test]
    fn issued_token_is_verified_with_its_claims() {
        let id = Uuid::now_v7();
        let token = keys().issue(id, "admin@kdo.fr".into(), vec!["ROLE_ADMIN".into()]).unwrap();
        let claims = keys().verify(&token).unwrap();
        assert_eq!(claims.sub, id);
        assert_eq!(claims.email, "admin@kdo.fr");
        assert_eq!(claims.roles, ["ROLE_ADMIN"]);
        assert_eq!(claims.exp - claims.iat, TOKEN_TTL_SECONDS);
        assert!(claims.iat.abs_diff(now()) <= 2);
    }

    #[test]
    fn token_signed_with_another_secret_is_refused() {
        let other = JwtKeys::from_secret("un-autre-secret-de-32-caracteres-au-moins");
        let token = other.issue(Uuid::now_v7(), "a@b.c".into(), vec![]).unwrap();
        assert!(matches!(keys().verify(&token), Err(AppError::Unauthorized)));
    }

    #[test]
    fn tampered_token_is_refused() {
        let token = keys().issue(Uuid::now_v7(), "a@b.c".into(), vec![]).unwrap();
        let (header_and_payload, signature) = token.rsplit_once('.').unwrap();
        // Rôle ajouté dans le payload, signature d'origine
        let forged_payload = keys().issue(Uuid::now_v7(), "a@b.c".into(), vec!["ROLE_ADMIN".into()]).unwrap();
        let forged_payload = forged_payload.split('.').nth(1).unwrap();
        let header = header_and_payload.split('.').next().unwrap();
        assert!(keys().verify(&format!("{header}.{forged_payload}.{signature}")).is_err());
        assert!(keys().verify("pas.un.token").is_err());
        assert!(keys().verify("").is_err());
    }

    #[test]
    fn expiration_is_strict() {
        assert!(keys().verify(&token_expiring_at(now() + 60)).is_ok());
        // Aucune marge (leeway = 0) : un token expiré depuis 1 s est refusé
        assert!(matches!(keys().verify(&token_expiring_at(now() - 1)), Err(AppError::Unauthorized)));
    }

    #[test]
    fn has_role() {
        let claims = Claims { sub: Uuid::now_v7(), email: String::new(), roles: vec!["ROLE_ADMIN".into()], iat: 0, exp: 0 };
        assert!(claims.has_role("ROLE_ADMIN"));
        assert!(!claims.has_role("ROLE_USER"));
        assert!(!claims.has_role("role_admin"));
    }

    #[test]
    #[should_panic(expected = "au moins 32 caractères")]
    fn short_secret_is_refused_at_startup() {
        JwtKeys::from_secret("trop-court");
    }
}
