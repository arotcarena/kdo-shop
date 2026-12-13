//! Outils communs aux tests d'intégration.

use std::path::{Path, PathBuf};

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

/// Secret de signature des tokens, propre aux tests
const JWT_SECRET: &str = "secret-des-tests-d-integration-0123456789";

pub const ADMIN_EMAIL: &str = "admin@test.local";
pub const ADMIN_PASSWORD: &str = "password";
/// Hash argon2id de "password" : calculé une fois, pas à chaque test
const ADMIN_PASSWORD_HASH: &str =
    "$argon2id$v=19$m=19456,t=2,p=1$lFhU77TJWMDtBjvKWEh+dQ$rmhwvk/m3JuCV0jSiANM27HZ1HWRI5NA1aEx5dMLy+0";

/// L'API d'un test : sa base (fournie par `#[sqlx::test]`) et son dossier
/// de fichiers, supprimé quand le test se termine.
pub struct TestApp {
    pub router: Router,
    pub db: PgPool,
    media_dir: PathBuf,
}

impl TestApp {
    pub fn new(db: PgPool) -> Self {
        let media_dir = std::env::temp_dir().join(format!("kdo-test-media-{}", Uuid::now_v7()));
        let router = api::app::router(db.clone(), JWT_SECRET, &media_dir);
        Self { router, db, media_dir }
    }

    pub fn media_dir(&self) -> &Path {
        &self.media_dir
    }

    /// Crée un administrateur et renvoie son token (connexion par la vraie route)
    pub async fn admin_token(&self) -> String {
        sqlx::query("INSERT INTO users (email, password_hash, roles) VALUES ($1, $2, ARRAY['ROLE_ADMIN'])")
            .bind(ADMIN_EMAIL)
            .bind(ADMIN_PASSWORD_HASH)
            .execute(&self.db)
            .await
            .expect("création de l'admin");
        let body = serde_json::json!({ "email": ADMIN_EMAIL, "password": ADMIN_PASSWORD });
        let response = send_json(&self.router, Method::POST, "/auth/login", None, Some(body)).await;
        assert_eq!(response.status, StatusCode::OK, "connexion de l'admin : {}", response.json);
        response.json["token"].as_str().expect("token").to_owned()
    }
}

impl Drop for TestApp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.media_dir);
    }
}

/// Réponse lue en entier
pub struct TestResponse {
    pub status: StatusCode,
    pub content_type: Option<String>,
    pub bytes: Vec<u8>,
    /// Corps en JSON (`Value::Null` s'il n'en est pas)
    pub json: Value,
}

pub async fn send(router: &Router, request: Request<Body>) -> TestResponse {
    let response = router.clone().oneshot(request).await.expect("réponse du routeur");
    let status = response.status();
    let content_type =
        response.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).map(str::to_owned);
    let bytes = response.into_body().collect().await.expect("corps de la réponse").to_bytes().to_vec();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    TestResponse { status, content_type, bytes, json }
}

/// Requête JSON (corps et réponse), avec un token admin facultatif
pub async fn send_json(
    router: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> TestResponse {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let request = match body {
        Some(body) => request.header(header::CONTENT_TYPE, "application/json").body(Body::from(body.to_string())),
        None => request.body(Body::empty()),
    };
    send(router, request.expect("requête")).await
}

/// Envoi de fichiers en `multipart/form-data` (comme le fait l'admin)
pub async fn send_files(
    router: &Router,
    method: Method,
    uri: &str,
    token: &str,
    field: &str,
    files: &[(&str, &[u8])],
) -> TestResponse {
    const BOUNDARY: &str = "----kdo-test-boundary";
    let mut body = Vec::new();
    for (name, bytes) in files {
        body.extend_from_slice(
            format!(
                "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"{field}\"; filename=\"{name}\"\r\n\
                 Content-Type: application/octet-stream\r\n\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(bytes);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{BOUNDARY}--\r\n").as_bytes());

    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={BOUNDARY}"))
        .body(Body::from(body))
        .expect("requête");
    send(router, request).await
}

/// Image PNG générée (dégradé), pour les uploads
pub fn png(width: u32, height: u32) -> Vec<u8> {
    use media::image::{ImageFormat, Rgb, RgbImage};
    let image = RgbImage::from_fn(width, height, |x, y| Rgb([(x % 256) as u8, (y % 256) as u8, 128]));
    let mut bytes = Vec::new();
    image.write_to(&mut std::io::Cursor::new(&mut bytes), ImageFormat::Png).expect("encodage PNG");
    bytes
}
