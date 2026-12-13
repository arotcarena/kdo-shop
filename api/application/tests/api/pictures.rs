//! Photos des produits : upload, positions, fichiers servis.

use axum::http::{Method, StatusCode};
use serde_json::json;
use sqlx::PgPool;

use crate::support::{TestApp, png, send_files, send_json};

/// Non-régression : des envois simultanés sur un même produit recevaient la
/// même position (la dernière position était lue avant d'attendre le
/// verrou du produit). Chaque photo doit avoir sa position (1 à n, sans
/// trou ni doublon), et son original comme sa vignette doivent être servis.
#[sqlx::test]
async fn simultaneous_uploads_get_distinct_positions_and_are_served(db: PgPool) {
    let app = TestApp::new(db);
    let token = app.admin_token().await;

    let created = send_json(
        &app.router,
        Method::POST,
        "/admin/products",
        Some(&token),
        Some(json!({ "designation": "Bougie parfumée" })),
    )
    .await;
    assert_eq!(created.status, StatusCode::CREATED);
    let product_id = created.json["id"].as_str().unwrap().to_owned();

    // 8 envois en parallèle, d'une photo chacun
    let image = png(400, 300);
    let uploads: Vec<_> = (0..8)
        .map(|i| {
            let (router, token, image) = (app.router.clone(), token.clone(), image.clone());
            let uri = format!("/admin/products/{product_id}/pictures");
            tokio::spawn(async move {
                send_files(&router, Method::POST, &uri, &token, "files", &[(&format!("photo-{i}.png"), &image)]).await
            })
        })
        .collect();
    for upload in uploads {
        let response = upload.await.unwrap();
        assert_eq!(response.status, StatusCode::OK, "{}", response.json);
    }

    let product = send_json(&app.router, Method::GET, &format!("/admin/products/{product_id}"), Some(&token), None).await;
    let pictures = product.json["pictures"].as_array().unwrap();
    let positions: Vec<i64> = pictures.iter().map(|p| p["position"].as_i64().unwrap()).collect();
    assert_eq!(positions, (1..=8).collect::<Vec<_>>(), "positions de 1 à 8, triées, sans doublon");

    // Original (1200 × 1200) et vignette product_card servis en WebP
    let file = pictures[0]["file"].as_str().unwrap();
    for url in [format!("/media/files/{file}"), format!("/media/cache/product_card/{file}")] {
        let response = send_json(&app.router, Method::GET, &url, None, None).await;
        assert_eq!(response.status, StatusCode::OK, "{url}");
        assert_eq!(response.content_type.as_deref(), Some("image/webp"), "{url}");
        assert!(response.bytes.len() <= 100_000, "{url} : {} octets", response.bytes.len());
    }
    assert!(app.media_dir().join("files").join(file).is_file());
}
