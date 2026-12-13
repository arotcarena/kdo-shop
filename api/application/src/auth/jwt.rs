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
