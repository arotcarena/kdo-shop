use std::sync::Arc;

use sqlx::PgPool;

use crate::auth::jwt::JwtKeys;
use media::Media;

/// État partagé entre tous les handlers.
/// Cloné à chaque requête : très peu coûteux (PgPool et Arc sont des pointeurs partagés).
#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    /// Clés de signature des tokens, construites une fois au démarrage
    pub jwt: Arc<JwtKeys>,
    /// Photos : traitement, stockage, filtres (Arc à l'intérieur)
    pub media: Media,
}
