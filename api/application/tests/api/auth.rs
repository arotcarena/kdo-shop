//! Santé de l'API, connexion et protection des routes d'administration.

use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{ADMIN_EMAIL, ADMIN_PASSWORD, TestApp, send, send_json};

#[sqlx::test]
async fn health_checks_the_database(db: PgPool) {
    let app = TestApp::new(db);
    let response = app.visitor().get("/health").await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.bytes, b"ok");
}

#[sqlx::test]
async fn login_gives_a_token_that_opens_the_admin(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let response = admin.get("/admin/products").await;
    assert_eq!(response.status, StatusCode::OK, "{}", response.json);
}

#[sqlx::test]
async fn login_email_ignores_case_and_surrounding_spaces(db: PgPool) {
    let app = TestApp::new(db);
    app.create_user(ADMIN_EMAIL, &["ROLE_ADMIN"]).await;
    let body = json!({ "email": format!("  {}  ", ADMIN_EMAIL.to_uppercase()), "password": ADMIN_PASSWORD });
    let response = app.visitor().post("/auth/login", body).await;
    assert_eq!(response.status, StatusCode::OK, "{}", response.json);
    assert!(response.json["token"].is_string());
}

#[sqlx::test]
async fn wrong_credentials_get_the_same_401(db: PgPool) {
    let app = TestApp::new(db);
    app.create_user(ADMIN_EMAIL, &["ROLE_ADMIN"]).await;
    let visitor = app.visitor();

    let wrong_password = visitor.post("/auth/login", json!({ "email": ADMIN_EMAIL, "password": "nope" })).await;
    let unknown_email = visitor.post("/auth/login", json!({ "email": "inconnu@test.local", "password": "nope" })).await;
    for response in [&wrong_password, &unknown_email] {
        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }
    // Rien ne permet de savoir si l'email a un compte
    assert_eq!(wrong_password.json, unknown_email.json);
}

/// Toutes les routes d'administration, avec un exemple d'URL
fn admin_routes() -> Vec<(Method, String)> {
    let id = Uuid::now_v7();
    vec![
        (Method::GET, "/admin/users".into()),
        (Method::GET, format!("/admin/users/{id}")),
        (Method::GET, "/admin/products".into()),
        (Method::POST, "/admin/products".into()),
        (Method::GET, format!("/admin/products/{id}")),
        (Method::PATCH, format!("/admin/products/{id}")),
        (Method::DELETE, format!("/admin/products/{id}")),
        (Method::POST, format!("/admin/products/{id}/pictures")),
        (Method::PUT, format!("/admin/products/{id}/pictures/order")),
        (Method::GET, "/admin/categories".into()),
        (Method::POST, "/admin/categories".into()),
        (Method::GET, format!("/admin/categories/{id}")),
        (Method::PATCH, format!("/admin/categories/{id}")),
        (Method::DELETE, format!("/admin/categories/{id}")),
        (Method::PUT, format!("/admin/categories/{id}/pictures/small")),
        (Method::DELETE, format!("/admin/pictures/{id}")),
    ]
}

async fn call(app: &TestApp, method: Method, uri: &str, authorization: Option<&str>) -> StatusCode {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(authorization) = authorization {
        request = request.header(header::AUTHORIZATION, authorization);
    }
    send(&app.router, request.body(Body::empty()).unwrap()).await.status
}

#[sqlx::test]
async fn every_admin_route_requires_a_valid_token(db: PgPool) {
    let app = TestApp::new(db);
    // Signé avec un autre secret que celui de l'API
    let foreign = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIwMTkzIiwiZW1haWwiOiJhIiwicm9sZXMiOlsiUk9MRV9BRE1JTiJdLCJpYXQiOjAsImV4cCI6OTk5OTk5OTk5OX0.c2lnbmF0dXJl";
    let foreign = format!("Bearer {foreign}");
    for (method, uri) in admin_routes() {
        for authorization in [None, Some("Bearer pas-un-token"), Some("Basic YWRtaW46cGFzc3dvcmQ="), Some(foreign.as_str())] {
            let status = call(&app, method.clone(), &uri, authorization).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri} avec {authorization:?}");
        }
    }
}

#[sqlx::test]
async fn every_admin_route_requires_the_admin_role(db: PgPool) {
    let app = TestApp::new(db);
    let token = app.token_for("client@test.local", &["ROLE_USER"]).await;
    for (method, uri) in admin_routes() {
        let response = send_json(&app.router, method.clone(), &uri, Some(&token), None).await;
        assert_eq!(response.status, StatusCode::FORBIDDEN, "{method} {uri}");
    }
}

#[sqlx::test]
async fn an_expired_admin_token_is_refused(db: PgPool) {
    use jsonwebtoken::{EncodingKey, Header, encode};

    let app = TestApp::new(db);
    let id = app.create_user(ADMIN_EMAIL, &["ROLE_ADMIN"]).await;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    // Bon secret, bon rôle, mais expiré depuis une seconde
    let claims = json!({ "sub": id, "email": ADMIN_EMAIL, "roles": ["ROLE_ADMIN"], "iat": now - 3600, "exp": now - 1 });
    let key = EncodingKey::from_secret(crate::support::JWT_SECRET.as_bytes()).unwrap();
    let expired = encode(&Header::default(), &claims, &key).unwrap();

    for (method, uri) in admin_routes() {
        let response = send_json(&app.router, method.clone(), &uri, Some(&expired), None).await;
        assert_eq!(response.status, StatusCode::UNAUTHORIZED, "{method} {uri}");
    }
    // Le même token, encore valide, ouvre l'admin : seul l'expiration le fait refuser
    let claims = json!({ "sub": id, "email": ADMIN_EMAIL, "roles": ["ROLE_ADMIN"], "iat": now, "exp": now + 60 });
    let valid = encode(&Header::default(), &claims, &key).unwrap();
    assert_eq!(send_json(&app.router, Method::GET, "/admin/products", Some(&valid), None).await.status, StatusCode::OK);
}
