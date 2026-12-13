//! Lanceur du serveur : tout le code est dans la lib `api` (src/lib.rs), pour
//! que les autres binaires (fixtures, imports…) réutilisent le même code.

#[tokio::main]
async fn main() {
    api::app::run().await;
}
