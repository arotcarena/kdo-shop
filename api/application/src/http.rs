//! Réponses HTTP communes aux handlers.

use serde::Serialize;
use uuid::Uuid;

/// Réponse d'une création (201) : l'id de la ressource créée
#[derive(Serialize)]
pub struct Created {
    pub id: Uuid,
}
