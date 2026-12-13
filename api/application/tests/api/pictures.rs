//! Photos des produits et des catégories : upload, positions, suppression,
//! fichiers servis.

use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{Client, TestApp, TestResponse, jpeg, png, send, send_files, send_json};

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

// --- Photos des produits -------------------------------------------------------

/// Photos d'un produit, triées par position : (nom d'origine, position)
fn names_and_positions(product: &Value) -> Vec<(String, i64)> {
    product["pictures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["name"].as_str().unwrap().to_owned(), p["position"].as_i64().unwrap()))
        .collect()
}

fn picture_ids(product: &Value) -> Vec<String> {
    product["pictures"].as_array().unwrap().iter().map(|p| p["id"].as_str().unwrap().to_owned()).collect()
}

/// Un produit avec 3 photos (a, b, c), dans cet ordre : son id et le produit
async fn product_with_three_pictures(admin: &Client) -> (String, Value) {
    let id = admin.create_product("Bougie").await;
    let image = png(300, 300);
    let files: [(&str, &[u8]); 3] = [("a.png", &image), ("b.png", &image), ("c.png", &image)];
    let response = admin.upload(Method::POST, &format!("/admin/products/{id}/pictures"), "files", &files, &[]).await;
    assert_eq!(response.status, StatusCode::OK, "{}", response.json);
    (id, response.json)
}

fn pairs(expected: &[(&str, i64)]) -> Vec<(String, i64)> {
    expected.iter().map(|(name, position)| (name.to_string(), *position)).collect()
}

#[sqlx::test]
async fn several_files_are_added_in_order_after_the_existing_ones(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let (id, product) = product_with_three_pictures(&admin).await;
    assert_eq!(names_and_positions(&product), pairs(&[("a.png", 1), ("b.png", 2), ("c.png", 3)]));

    let image = jpeg(200, 100);
    let response = admin
        .upload(Method::POST, &format!("/admin/products/{id}/pictures"), "files", &[("d.jpg", &image)], &[("alt", " Bougie allumée ")])
        .await;
    assert_eq!(response.status, StatusCode::OK, "{}", response.json);
    let added = &response.json["pictures"][3];
    assert_eq!((added["name"].as_str(), added["position"].as_i64()), (Some("d.jpg"), Some(4)));
    assert_eq!(added["alt"], "Bougie allumée");
    let size = added["size"].as_u64().unwrap();
    assert!(size > 0 && size <= 100_000, "{size}");
    // Original + vignette product_card pour chacune
    assert_eq!(app.stored_files().len(), 8);
}

#[sqlx::test]
async fn the_site_shows_the_pictures_in_order_and_the_first_on_the_card(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let bougies = admin.create_category("Bougies", None).await;
    let (id, product) = product_with_three_pictures(&admin).await;
    admin.patch(&format!("/admin/products/{id}"), json!({ "categoryIds": [bougies] })).await;
    let files: Vec<&str> = product["pictures"].as_array().unwrap().iter().map(|p| p["file"].as_str().unwrap()).collect();

    let visitor = app.visitor();
    let page = visitor.get("/products/bougie").await;
    assert_eq!(
        page.json["pictures"],
        json!([{ "file": files[0], "alt": "" }, { "file": files[1], "alt": "" }, { "file": files[2], "alt": "" }])
    );
    let card = &visitor.get("/categories/bougies/products").await.json["items"][0];
    assert_eq!(card["picture"], json!({ "file": files[0], "alt": "" }));
    let listed = &admin.get("/admin/products").await.json["items"][0];
    assert_eq!(listed["picture"]["file"], files[0]);
}

#[sqlx::test]
async fn upload_is_all_or_nothing(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let id = admin.create_product("Bougie").await;
    let uri = format!("/admin/products/{id}/pictures");
    let image = png(300, 300);

    let response = admin
        .upload(Method::POST, &uri, "files", &[("ok.png", &image), ("doc.pdf", b"%PDF-1.7"), ("ok2.png", &image)], &[])
        .await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response.json["violations"],
        json!([{ "field": "files", "message": "« doc.pdf » n'est pas une image JPEG, PNG ou WebP." }])
    );
    let mut truncated = image.clone();
    truncated.truncate(100);
    let response = admin.upload(Method::POST, &uri, "files", &[("abime.png", &truncated)], &[]).await;
    assert_eq!(response.json["violations"][0]["message"], "« abime.png » est illisible ou endommagée.");

    assert_eq!(admin.get(&format!("/admin/products/{id}")).await.json["pictures"], json!([]));
    assert!(app.stored_files().is_empty(), "{:?}", app.stored_files());
}

#[sqlx::test]
async fn upload_form_is_validated(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let id = admin.create_product("Bougie").await;
    let uri = format!("/admin/products/{id}/pictures");
    let image = png(100, 100);

    let none = admin.upload(Method::POST, &uri, "files", &[], &[("alt", "x")]).await;
    assert_eq!(none.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(none.json["violations"], json!([{ "field": "files", "message": "Aucun fichier envoyé." }]));

    // Mauvais nom de champ : comme aucun fichier
    let wrong_field = admin.upload(Method::POST, &uri, "file", &[("a.png", &image)], &[]).await;
    assert_eq!(wrong_field.json["violations"][0]["field"], "files");

    let long_alt = "a".repeat(256);
    let alt = admin.upload(Method::POST, &uri, "files", &[("a.png", &image)], &[("alt", &long_alt)]).await;
    assert_eq!(alt.json["violations"], json!([{ "field": "alt", "message": "255 caractères maximum." }]));
    assert!(app.stored_files().is_empty());
}

#[sqlx::test]
async fn upload_to_an_unknown_product_keeps_no_file(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let image = png(100, 100);
    let uri = format!("/admin/products/{}/pictures", Uuid::now_v7());
    let response = admin.upload(Method::POST, &uri, "files", &[("a.png", &image)], &[]).await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);
    assert!(app.stored_files().is_empty(), "{:?}", app.stored_files());
}

#[sqlx::test]
async fn reorder_sets_the_new_positions(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let (id, product) = product_with_three_pictures(&admin).await;
    let ids = picture_ids(&product);

    let response = admin
        .put(&format!("/admin/products/{id}/pictures/order"), json!({ "pictureIds": [ids[2], ids[0], ids[1]] }))
        .await;
    assert_eq!(response.status, StatusCode::OK, "{}", response.json);
    assert_eq!(names_and_positions(&response.json), pairs(&[("c.png", 1), ("a.png", 2), ("b.png", 3)]));
    let page = app.visitor().get("/products/bougie").await;
    assert_eq!(page.json["pictures"][0]["file"], response.json["pictures"][0]["file"]);
}

#[sqlx::test]
async fn reorder_needs_every_picture_exactly_once(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let (id, product) = product_with_three_pictures(&admin).await;
    let ids = picture_ids(&product);
    let (_, other) = product_with_three_pictures(&admin).await;
    let foreign = picture_ids(&other)[0].clone();
    let uri = format!("/admin/products/{id}/pictures/order");

    for order in [
        json!([ids[0], ids[1]]),
        json!([ids[0], ids[1], ids[1]]),
        json!([ids[0], ids[1], foreign]),
        json!([ids[0], ids[1], ids[2], foreign]),
    ] {
        let response = admin.put(&uri, json!({ "pictureIds": order })).await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY, "{order}");
        assert_eq!(response.json["violations"][0]["field"], "pictureIds");
    }
    let product = admin.get(&format!("/admin/products/{id}")).await.json;
    assert_eq!(names_and_positions(&product), pairs(&[("a.png", 1), ("b.png", 2), ("c.png", 3)]));

    let unknown = admin.put(&format!("/admin/products/{}/pictures/order", Uuid::now_v7()), json!({ "pictureIds": [] })).await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn deleting_a_picture_shifts_the_next_ones_and_removes_its_files(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let (id, product) = product_with_three_pictures(&admin).await;
    let deleted = &product["pictures"][0];
    let file = deleted["file"].as_str().unwrap();

    let response = admin.delete(&format!("/admin/pictures/{}", deleted["id"].as_str().unwrap())).await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
    let product = admin.get(&format!("/admin/products/{id}")).await.json;
    assert_eq!(names_and_positions(&product), pairs(&[("b.png", 1), ("c.png", 2)]));
    assert_eq!(app.stored_files().len(), 4);
    assert!(!app.stored_files().iter().any(|stored| stored.ends_with(file)));
    let visitor = app.visitor();
    assert_eq!(visitor.get(&format!("/media/files/{file}")).await.status, StatusCode::NOT_FOUND);
    assert_eq!(visitor.get(&format!("/media/cache/product_card/{file}")).await.status, StatusCode::NOT_FOUND);

    let again = admin.delete(&format!("/admin/pictures/{}", deleted["id"].as_str().unwrap())).await;
    assert_eq!(again.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn deleting_a_product_removes_its_files(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let (id, _) = product_with_three_pictures(&admin).await;
    assert_eq!(app.stored_files().len(), 6);
    assert_eq!(admin.delete(&format!("/admin/products/{id}")).await.status, StatusCode::NO_CONTENT);
    assert!(app.stored_files().is_empty(), "{:?}", app.stored_files());
}

// --- Photos des catégories -------------------------------------------------------

async fn set_category_picture(admin: &Client, id: &str, slot: &str, name: &str, image: &[u8]) -> TestResponse {
    admin
        .upload(Method::PUT, &format!("/admin/categories/{id}/pictures/{slot}"), "file", &[(name, image)], &[("alt", "Photo")])
        .await
}

fn dimensions(bytes: &[u8]) -> (u32, u32) {
    let image = media::image::load_from_memory(bytes).unwrap();
    (image.width(), image.height())
}

#[sqlx::test]
async fn category_small_and_large_pictures_are_set_and_replaced(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let maison = admin.create_category("Maison", None).await;
    let bougies = admin.create_category("Bougies", Some(&maison)).await;
    let image = png(1600, 900);

    let small = set_category_picture(&admin, &bougies, "small", "petite.png", &image).await;
    assert_eq!(small.status, StatusCode::OK, "{}", small.json);
    assert_eq!(small.json["smallPicture"]["name"], "petite.png");
    assert_eq!(small.json["smallPicture"]["alt"], "Photo");
    assert!(small.json["largePicture"].is_null());
    let large = set_category_picture(&admin, &bougies, "large", "grande.png", &image).await;
    let small_file = large.json["smallPicture"]["file"].as_str().unwrap().to_owned();
    let large_file = large.json["largePicture"]["file"].as_str().unwrap().to_owned();

    // Formats du site : 250 × 250 et 1200 × 675
    let visitor = app.visitor();
    assert_eq!(dimensions(&visitor.get(&format!("/media/files/{small_file}")).await.bytes), (250, 250));
    assert_eq!(dimensions(&visitor.get(&format!("/media/files/{large_file}")).await.bytes), (1200, 675));

    let page = visitor.get("/categories/bougies").await.json;
    assert_eq!(page["smallPicture"], json!({ "file": small_file, "alt": "Photo" }));
    assert_eq!(page["largePicture"], json!({ "file": large_file, "alt": "Photo" }));
    // La petite photo sert aussi à la card de la sous-catégorie, sur la page du parent
    let parent = visitor.get("/categories/maison").await.json;
    assert_eq!(parent["children"][0]["smallPicture"], json!({ "file": small_file, "alt": "Photo" }));

    // Remplacée : l'ancien fichier est supprimé
    let replaced = set_category_picture(&admin, &bougies, "small", "nouvelle.png", &image).await;
    assert_eq!(replaced.json["smallPicture"]["name"], "nouvelle.png");
    assert_eq!(replaced.json["largePicture"]["file"], large_file.as_str());
    assert_eq!(visitor.get(&format!("/media/files/{small_file}")).await.status, StatusCode::NOT_FOUND);
    assert_eq!(app.stored_files().len(), 2);
}

#[sqlx::test]
async fn category_picture_can_be_deleted(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let id = admin.create_category("Maison", None).await;
    let set = set_category_picture(&admin, &id, "large", "grande.png", &png(400, 300)).await;
    let picture_id = set.json["largePicture"]["id"].as_str().unwrap();

    assert_eq!(admin.delete(&format!("/admin/pictures/{picture_id}")).await.status, StatusCode::NO_CONTENT);
    assert!(admin.get(&format!("/admin/categories/{id}")).await.json["largePicture"].is_null());
    assert!(app.visitor().get("/categories/maison").await.json["largePicture"].is_null());
    assert!(app.stored_files().is_empty());
}

#[sqlx::test]
async fn deleting_a_category_removes_its_pictures(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let id = admin.create_category("Maison", None).await;
    set_category_picture(&admin, &id, "small", "petite.png", &png(300, 300)).await;
    set_category_picture(&admin, &id, "large", "grande.png", &png(300, 300)).await;
    assert_eq!(app.stored_files().len(), 2);

    assert_eq!(admin.delete(&format!("/admin/categories/{id}")).await.status, StatusCode::NO_CONTENT);
    assert!(app.stored_files().is_empty(), "{:?}", app.stored_files());
}

#[sqlx::test]
async fn category_picture_errors_keep_no_file(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let id = admin.create_category("Maison", None).await;
    let image = png(300, 300);

    let unknown = set_category_picture(&admin, &Uuid::now_v7().to_string(), "small", "a.png", &image).await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    let invalid = set_category_picture(&admin, &id, "small", "doc.pdf", b"%PDF-1.7").await;
    assert_eq!(invalid.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(invalid.json["violations"][0]["field"], "file");
    let none = admin.upload(Method::PUT, &format!("/admin/categories/{id}/pictures/small"), "file", &[], &[]).await;
    assert_eq!(none.json["violations"], json!([{ "field": "file", "message": "Aucun fichier envoyé." }]));
    let slot = set_category_picture(&admin, &id, "medium", "a.png", &image).await;
    assert_eq!(slot.status, StatusCode::BAD_REQUEST);

    assert!(app.stored_files().is_empty(), "{:?}", app.stored_files());
    assert!(admin.get(&format!("/admin/categories/{id}")).await.json["smallPicture"].is_null());
}

// --- Service des fichiers (/media) -------------------------------------------------

#[sqlx::test]
async fn files_are_cached_for_a_year_but_not_404s(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let (_, product) = product_with_three_pictures(&admin).await;
    let file = product["pictures"][0]["file"].as_str().unwrap();

    let response = send(&app.router, Request::get(format!("/media/files/{file}")).body(Body::empty()).unwrap()).await;
    assert_eq!(response.status, StatusCode::OK);
    let cache = response.headers.get(header::CACHE_CONTROL).map(|v| v.to_str().unwrap().to_owned());
    assert_eq!(cache.as_deref(), Some("public, max-age=31536000, immutable"));

    let missing = send(&app.router, Request::get("/media/files/dir_1/dir_1/dir_1/absent-00000000.webp").body(Body::empty()).unwrap()).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    assert!(missing.headers.get(header::CACHE_CONTROL).is_none());
}

#[sqlx::test]
async fn only_webp_files_are_served(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    product_with_three_pictures(&admin).await;
    let visitor = app.visitor();
    // Le compteur de rangement existe sur le disque, mais n'est pas servi
    assert!(app.media_dir().join("files/.sequence").is_file());
    for uri in [
        "/media/files/.sequence",
        "/media/files/dir_1",
        "/media/files/dir_1/dir_1/dir_1/a.png",
        "/media/cache/product_card/../../files/.sequence",
        "/media/cache/inconnu/dir_1/dir_1/dir_1/a.webp",
        "/media/autre/a.webp",
    ] {
        assert_eq!(visitor.get(uri).await.status, StatusCode::NOT_FOUND, "{uri}");
    }
}

#[sqlx::test]
async fn a_missing_thumbnail_is_generated_again_on_demand(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let (_, product) = product_with_three_pictures(&admin).await;
    let file = product["pictures"][0]["file"].as_str().unwrap();
    // Cache vidé (ex. : nouveau filtre, ou dossier cache supprimé)
    std::fs::remove_dir_all(app.media_dir().join("cache")).unwrap();

    let response = app.visitor().get(&format!("/media/cache/product_card/{file}")).await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.content_type.as_deref(), Some("image/webp"));
    assert_eq!(dimensions(&response.bytes), (250, 250));
    assert!(app.media_dir().join("cache/product_card").join(file).is_file());
}
