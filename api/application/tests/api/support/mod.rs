//! Outils communs aux tests d'intégration.

use std::path::{Path, PathBuf};

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

/// Secret de signature des tokens, propre aux tests
pub const JWT_SECRET: &str = "secret-des-tests-d-integration-0123456789";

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
        self.token_for(ADMIN_EMAIL, &["ROLE_ADMIN"]).await
    }

    /// Un client HTTP connecté en administrateur
    pub async fn admin(&self) -> Client {
        Client { router: self.router.clone(), token: Some(self.admin_token().await) }
    }

    /// Un client HTTP anonyme (visiteur du site)
    pub fn visitor(&self) -> Client {
        Client { router: self.router.clone(), token: None }
    }

    /// Crée un utilisateur (mot de passe `ADMIN_PASSWORD`) avec ces rôles
    pub async fn create_user(&self, email: &str, roles: &[&str]) -> Uuid {
        sqlx::query_scalar("INSERT INTO users (email, password_hash, roles) VALUES ($1, $2, $3) RETURNING id")
            .bind(email)
            .bind(ADMIN_PASSWORD_HASH)
            .bind(roles)
            .fetch_one(&self.db)
            .await
            .expect("création de l'utilisateur")
    }

    /// Crée un utilisateur avec ces rôles et renvoie son token
    pub async fn token_for(&self, email: &str, roles: &[&str]) -> String {
        self.create_user(email, roles).await;
        let body = serde_json::json!({ "email": email, "password": ADMIN_PASSWORD });
        let response = send_json(&self.router, Method::POST, "/auth/login", None, Some(body)).await;
        assert_eq!(response.status, StatusCode::OK, "connexion de {email} : {}", response.json);
        response.json["token"].as_str().expect("token").to_owned()
    }

    /// Tous les fichiers enregistrés (originaux et vignettes), en chemins relatifs
    pub fn stored_files(&self) -> Vec<String> {
        fn walk(dir: &Path, root: &Path, out: &mut Vec<String>) {
            let Ok(entries) = std::fs::read_dir(dir) else { return };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, root, out);
                } else if path.extension().is_some_and(|e| e == "webp") {
                    out.push(path.strip_prefix(root).unwrap().to_string_lossy().into_owned());
                }
            }
        }
        let mut files = Vec::new();
        walk(&self.media_dir, &self.media_dir, &mut files);
        files.sort();
        files
    }
}

/// Client HTTP d'un test : le routeur et, s'il est connecté, son token
#[derive(Clone)]
pub struct Client {
    pub router: Router,
    pub token: Option<String>,
}

impl Client {
    pub async fn get(&self, uri: &str) -> TestResponse {
        send_json(&self.router, Method::GET, uri, self.token.as_deref(), None).await
    }

    pub async fn post(&self, uri: &str, body: Value) -> TestResponse {
        send_json(&self.router, Method::POST, uri, self.token.as_deref(), Some(body)).await
    }

    pub async fn patch(&self, uri: &str, body: Value) -> TestResponse {
        send_json(&self.router, Method::PATCH, uri, self.token.as_deref(), Some(body)).await
    }

    pub async fn put(&self, uri: &str, body: Value) -> TestResponse {
        send_json(&self.router, Method::PUT, uri, self.token.as_deref(), Some(body)).await
    }

    pub async fn delete(&self, uri: &str) -> TestResponse {
        send_json(&self.router, Method::DELETE, uri, self.token.as_deref(), None).await
    }

    /// Envoi de fichiers (`multipart/form-data`) et de champs texte
    pub async fn upload(&self, method: Method, uri: &str, field: &str, files: &[(&str, &[u8])], texts: &[(&str, &str)]) -> TestResponse {
        let token = self.token.as_deref().expect("upload : client non connecté");
        send_form(&self.router, method, uri, token, field, files, texts).await
    }

    /// Crée une catégorie (et son parent éventuel) : son id
    pub async fn create_category(&self, designation: &str, parent_id: Option<&str>) -> String {
        let response = self.post("/admin/categories", json!({ "designation": designation, "parentId": parent_id })).await;
        assert_eq!(response.status, StatusCode::CREATED, "création de {designation} : {}", response.json);
        response.json["id"].as_str().unwrap().to_owned()
    }

    /// Crée un produit : son id
    pub async fn create_product(&self, designation: &str) -> String {
        let response = self.post("/admin/products", json!({ "designation": designation })).await;
        assert_eq!(response.status, StatusCode::CREATED, "création de {designation} : {}", response.json);
        response.json["id"].as_str().unwrap().to_owned()
    }

    /// Crée un produit rangé dans ces catégories, avec ce prix : son id
    pub async fn create_product_in(&self, designation: &str, category_ids: &[&str], price: i32) -> String {
        let id = self.create_product(designation).await;
        let response = self
            .patch(&format!("/admin/products/{id}"), json!({ "categoryIds": category_ids, "priceStandard": price }))
            .await;
        assert_eq!(response.status, StatusCode::OK, "{}", response.json);
        id
    }

    /// Slug d'une ressource de l'admin (`/admin/products/{id}`…)
    pub async fn slug_of(&self, uri: &str) -> String {
        self.get(uri).await.json["slug"].as_str().expect("slug").to_owned()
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
    pub headers: axum::http::HeaderMap,
    pub content_type: Option<String>,
    pub bytes: Vec<u8>,
    /// Corps en JSON (`Value::Null` s'il n'en est pas)
    pub json: Value,
}

pub async fn send(router: &Router, request: Request<Body>) -> TestResponse {
    let response = router.clone().oneshot(request).await.expect("réponse du routeur");
    let status = response.status();
    let headers = response.headers().clone();
    let content_type =
        response.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).map(str::to_owned);
    let bytes = response.into_body().collect().await.expect("corps de la réponse").to_bytes().to_vec();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    TestResponse { status, headers, content_type, bytes, json }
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
    send_form(router, method, uri, token, field, files, &[]).await
}

/// Formulaire `multipart/form-data` : fichiers (champ `field`) et champs texte
pub async fn send_form(
    router: &Router,
    method: Method,
    uri: &str,
    token: &str,
    field: &str,
    files: &[(&str, &[u8])],
    texts: &[(&str, &str)],
) -> TestResponse {
    const BOUNDARY: &str = "----kdo-test-boundary";
    let mut body = Vec::new();
    for (name, value) in texts {
        body.extend_from_slice(
            format!("--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n").as_bytes(),
        );
    }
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
    encoded(width, height, media::image::ImageFormat::Png)
}

/// Image JPEG générée (dégradé), pour les uploads
pub fn jpeg(width: u32, height: u32) -> Vec<u8> {
    encoded(width, height, media::image::ImageFormat::Jpeg)
}

fn encoded(width: u32, height: u32, format: media::image::ImageFormat) -> Vec<u8> {
    use media::image::{Rgb, RgbImage};
    let image = RgbImage::from_fn(width, height, |x, y| Rgb([(x % 256) as u8, (y % 256) as u8, 128]));
    let mut bytes = Vec::new();
    image.write_to(&mut std::io::Cursor::new(&mut bytes), format).expect("encodage de l'image");
    bytes
}
