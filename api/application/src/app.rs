//! Démarrage du serveur : logs, pool, migrations, CORS, routeur.

use std::{path::PathBuf, sync::Arc};

use axum::{
    Router,
    extract::State,
    http::{
        HeaderValue, Method, StatusCode,
        header::{AUTHORIZATION, CONTENT_TYPE},
    },
    routing::get,
};
use sqlx::{PgPool, postgres::PgPoolOptions};
use tower_http::cors::CorsLayer;
use tracing_subscriber::EnvFilter;

use crate::{auth, categories, config, pictures, products, users};
use crate::{auth::jwt::JwtKeys, state::AppState};

pub async fn run() {
    // Logs : niveau piloté par RUST_LOG (dans .env), "info" par défaut
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL manquante");

    // Pool de connexions créé une seule fois au démarrage, partagé par tous les handlers
    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .expect("Connexion à PostgreSQL impossible");

    // Applique les migrations de ./migrations qui ne l'ont pas encore été
    // (elles sont embarquées dans le binaire à la compilation)
    sqlx::migrate!()
        .run(&db)
        .await
        .expect("Échec des migrations");

    let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET manquante");
    let app = router(db, &jwt_secret, config::MEDIA_DIR);

    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".into());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .expect("Impossible d'écouter sur le port");

    tracing::info!("API en écoute sur le port {port}");
    axum::serve(listener, app).await.expect("Erreur du serveur");
}

/// L'API complète (routes, CORS, fichiers) à partir de ses dépendances.
/// Utilisée par `run`, et par les tests d'intégration qui l'appellent en
/// mémoire, sans serveur HTTP (base de test, dossier de fichiers temporaire).
pub fn router(db: PgPool, jwt_secret: &str, media_dir: impl Into<PathBuf>) -> Router {
    // Clés de signature des tokens, une seule fois au démarrage
    let jwt = Arc::new(JwtKeys::from_secret(jwt_secret));

    // Photos : traitement, stockage et filtres (voir crates/media et src/pictures)
    let media = pictures::presets::media(media_dir);

    Router::new()
        .route("/health", get(health))
        .merge(auth::router())
        .merge(users::router())
        .merge(categories::router())
        .merge(products::router())
        .merge(pictures::router())
        .layer(cors_layer())
        // Photos et vignettes : pas de CORS (balises <img>), cache navigateur d'un an
        .nest_service("/media", media::serve::service(media.clone()))
        .with_state(AppState { db, jwt, media })
}

/// Vérifie que l'API répond ET que la base est joignable
async fn health(State(state): State<AppState>) -> Result<&'static str, StatusCode> {
    sqlx::query("SELECT 1")
        .execute(&state.db)
        .await
        .map(|_| "ok")
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)
}

/// CORS : autorise le navigateur à appeler l'API directement depuis le front
/// (sans repasser par le serveur Next, donc sans saut réseau supplémentaire).
/// Origines autorisées dans CORS_ORIGINS (séparées par des virgules).
fn cors_layer() -> CorsLayer {
    let origins: Vec<HeaderValue> = std::env::var("CORS_ORIGINS")
        .unwrap_or_else(|_| "http://localhost:3000".into())
        .split(',')
        .map(|origin| origin.trim().parse().expect("CORS_ORIGINS invalide"))
        .collect();

    CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::PATCH, Method::DELETE])
        // JSON et token de l'admin
        .allow_headers([CONTENT_TYPE, AUTHORIZATION])
        // Le navigateur garde la réponse au preflight 24 h
        .max_age(std::time::Duration::from_secs(86_400))
}
