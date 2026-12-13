//! Utilisateurs (routes d'administration).

use axum::http::StatusCode;
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::TestApp;

#[sqlx::test]
async fn list_is_paginated_by_cursor_in_creation_order(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    for i in 1..=3 {
        app.create_user(&format!("client{i}@test.local"), &[]).await;
    }

    let first = admin.get("/admin/users?limit=3").await;
    assert_eq!(first.status, StatusCode::OK);
    let emails: Vec<&str> = first.json["items"].as_array().unwrap().iter().map(|u| u["email"].as_str().unwrap()).collect();
    assert_eq!(emails, ["admin@test.local", "client1@test.local", "client2@test.local"]);
    let cursor = first.json["nextCursor"].as_str().expect("page suivante");

    let second = admin.get(&format!("/admin/users?limit=3&after={cursor}")).await;
    let items = second.json["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["email"], "client3@test.local");
    assert!(second.json["nextCursor"].is_null());
}

#[sqlx::test]
async fn password_hash_is_never_exposed(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let list = admin.get("/admin/users").await;
    let user = &list.json["items"][0];
    let mut keys: Vec<&str> = user.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["createdAt", "email", "id", "roles", "updatedAt"]);
    assert_eq!(user["roles"], serde_json::json!(["ROLE_ADMIN"]));
    assert!(!list.json.to_string().contains("argon2"));
}

#[sqlx::test]
async fn get_one_user(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let id = app.create_user("client@test.local", &[]).await;

    let response = admin.get(&format!("/admin/users/{id}")).await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.json["email"], "client@test.local");

    assert_eq!(admin.get(&format!("/admin/users/{}", Uuid::now_v7())).await.status, StatusCode::NOT_FOUND);
    assert_eq!(admin.get("/admin/users/pas-un-uuid").await.status, StatusCode::BAD_REQUEST);
}
