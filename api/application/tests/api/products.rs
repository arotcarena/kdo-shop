//! Produits : liste d'une catégorie, page produit, prix et remises,
//! administration (création, édition, catégories, suppression).

use axum::http::StatusCode;
use chrono::{Duration, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::TestApp;

fn designations(items: &Value) -> Vec<&str> {
    items.as_array().unwrap().iter().map(|item| item["designation"].as_str().unwrap()).collect()
}

// --- Site : liste d'une catégorie ----------------------------------------------

#[sqlx::test]
async fn category_products_are_paginated_by_cursor(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let bougies = admin.create_category("Bougies", None).await;
    for i in 1..=5 {
        admin.create_product_in(&format!("Bougie {i}"), &[&bougies], 1000 + i).await;
    }
    // Un produit d'une autre catégorie n'apparaît pas
    let vases = admin.create_category("Vases", None).await;
    admin.create_product_in("Vase", &[&vases], 2000).await;

    let visitor = app.visitor();
    let mut seen = Vec::new();
    let mut uri = "/categories/bougies/products?limit=2".to_owned();
    let mut pages = 0;
    loop {
        let page = visitor.get(&uri).await;
        assert_eq!(page.status, StatusCode::OK);
        pages += 1;
        seen.extend(designations(&page.json["items"]).into_iter().map(str::to_owned));
        match page.json["nextCursor"].as_str() {
            Some(cursor) => uri = format!("/categories/bougies/products?limit=2&after={cursor}"),
            None => break,
        }
    }
    assert_eq!(pages, 3);
    assert_eq!(seen, ["Bougie 1", "Bougie 2", "Bougie 3", "Bougie 4", "Bougie 5"]);
}

#[sqlx::test]
async fn product_card_has_what_the_listing_displays(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let bougies = admin.create_category("Bougies", None).await;
    let id = admin.create_product_in("Bougie vanille", &[&bougies], 1290).await;
    admin.patch(&format!("/admin/products/{id}"), json!({ "shortDescription": "Douce et sucrée" })).await;

    let page = app.visitor().get("/categories/bougies/products").await;
    assert_eq!(
        page.json,
        json!({
            "items": [{
                "id": id,
                "slug": "bougie-vanille",
                "designation": "Bougie vanille",
                "shortDescription": "Douce et sucrée",
                "price": { "standard": 1290, "discount": null, "discountExpiresAt": null },
                "picture": null,
            }],
            "nextCursor": null,
        })
    );
}

#[sqlx::test]
async fn a_product_appears_once_in_each_ancestor_category(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let maison = admin.create_category("Maison", None).await;
    let bougies = admin.create_category("Bougies", Some(&maison)).await;
    let vases = admin.create_category("Vases", Some(&maison)).await;
    admin.create_product_in("Bougie vase", &[&bougies, &vases], 1290).await;

    let visitor = app.visitor();
    for slug in ["maison", "bougies", "vases"] {
        let page = visitor.get(&format!("/categories/{slug}/products")).await;
        assert_eq!(designations(&page.json["items"]), ["Bougie vase"], "{slug}");
    }
}

#[sqlx::test]
async fn unknown_category_has_no_products(db: PgPool) {
    let app = TestApp::new(db);
    let page = app.visitor().get("/categories/inconnue/products").await;
    assert_eq!(page.status, StatusCode::OK);
    assert_eq!(page.json, json!({ "items": [], "nextCursor": null }));
}

// --- Site : page produit -------------------------------------------------------

#[sqlx::test]
async fn product_page_lists_only_the_chosen_categories(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let maison = admin.create_category("Maison", None).await;
    let vases = admin.create_category("Vases", Some(&maison)).await;
    let bougies = admin.create_category("Bougies", Some(&maison)).await;
    admin.create_product_in("Bougie vase", &[&vases, &bougies], 1290).await;

    let page = app.visitor().get("/products/bougie-vase").await;
    assert_eq!(page.status, StatusCode::OK);
    assert_eq!(page.json["designation"], "Bougie vase");
    assert_eq!(page.json["price"], json!({ "standard": 1290, "discount": null, "discountExpiresAt": null }));
    // Pas Maison (ancêtre ajouté automatiquement), triées par désignation
    assert_eq!(
        page.json["categories"],
        json!([{ "slug": "bougies", "designation": "Bougies" }, { "slug": "vases", "designation": "Vases" }])
    );
    assert_eq!(page.json["pictures"], json!([]));
}

#[sqlx::test]
async fn unknown_product_is_a_404(db: PgPool) {
    let app = TestApp::new(db);
    assert_eq!(app.visitor().get("/products/inconnu").await.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn the_site_shows_a_discount_only_while_it_is_valid(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let bougies = admin.create_category("Bougies", None).await;
    let id = admin.create_product_in("Bougie", &[&bougies], 1290).await;
    let uri = format!("/admin/products/{id}");
    let visitor = app.visitor();
    let public_price = || async { visitor.get("/products/bougie").await.json["price"].clone() };
    let card_price = || async { visitor.get("/categories/bougies/products").await.json["items"][0]["price"].clone() };

    // Sans date de fin
    admin.patch(&uri, json!({ "priceDiscount": 990 })).await;
    let expected = json!({ "standard": 1290, "discount": 990, "discountExpiresAt": null });
    assert_eq!(public_price().await, expected);
    assert_eq!(card_price().await, expected);

    // En cours
    let tomorrow = (Utc::now() + Duration::days(1)).to_rfc3339();
    admin.patch(&uri, json!({ "priceDiscountExpiresAt": tomorrow })).await;
    let price = public_price().await;
    assert_eq!(price["discount"], 990);
    assert!(price["discountExpiresAt"].is_string());

    // Expirée : plus de remise sur le site…
    let yesterday = (Utc::now() - Duration::days(1)).to_rfc3339();
    admin.patch(&uri, json!({ "priceDiscountExpiresAt": yesterday })).await;
    let expected = json!({ "standard": 1290, "discount": null, "discountExpiresAt": null });
    assert_eq!(public_price().await, expected);
    assert_eq!(card_price().await, expected);
    // … mais l'admin voit ce qui est enregistré
    let admin_price = &admin.get(&uri).await.json["price"];
    assert_eq!(admin_price["discount"], 990);
    assert!(admin_price["discountExpiresAt"].is_string());
    let listed = &admin.get("/admin/products").await.json["items"][0]["price"];
    assert_eq!(listed["discount"], 990);
}

// --- Admin : création et lecture -----------------------------------------------

#[sqlx::test]
async fn create_starts_an_empty_product(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let id = admin.create_product(" Bougie parfumée ").await;

    let product = admin.get(&format!("/admin/products/{id}")).await;
    assert_eq!(product.status, StatusCode::OK);
    assert_eq!(product.json["id"], id.as_str());
    assert_eq!(product.json["slug"], "bougie-parfumee");
    assert_eq!(product.json["designation"], "Bougie parfumée");
    assert_eq!(product.json["metaTitle"], "Bougie parfumée");
    assert_eq!(product.json["price"], json!({ "standard": 0, "discount": null, "discountExpiresAt": null }));
    assert_eq!(product.json["categoryIds"], json!([]));
    assert_eq!(product.json["pictures"], json!([]));

    let duplicate = admin.create_product("Bougie parfumée").await;
    let slug = admin.slug_of(&format!("/admin/products/{duplicate}")).await;
    assert!(slug.starts_with("bougie-parfumee-") && slug.len() > "bougie-parfumee-".len(), "{slug}");
}

#[sqlx::test]
async fn create_requires_a_designation(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let response = admin.post("/admin/products", json!({ "designation": " " })).await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response.json["violations"], json!([{ "field": "designation", "message": "Ce champ est obligatoire." }]));
    assert_eq!(admin.get("/admin/products").await.json["totalItems"], 0);
}

#[sqlx::test]
async fn admin_list_is_newest_first_searchable_and_paginated(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    for name in ["Bougie vanille", "Vase", "bougie cèdre", "Bol_bleu", "Bolableu"] {
        admin.create_product(name).await;
    }

    let page = admin.get("/admin/products?page=1&itemsPerPage=2").await;
    assert_eq!(page.json["totalItems"], 5);
    assert_eq!(designations(&page.json["items"]), ["Bolableu", "Bol_bleu"]);
    let last = admin.get("/admin/products?page=3&itemsPerPage=2").await;
    assert_eq!(designations(&last.json["items"]), ["Bougie vanille"]);
    let beyond = admin.get("/admin/products?page=9&itemsPerPage=2").await;
    assert_eq!((beyond.json["items"].clone(), beyond.json["totalItems"].clone()), (json!([]), json!(5)));

    let search = admin.get("/admin/products?search=BOUGIE").await;
    assert_eq!(designations(&search.json["items"]), ["bougie cèdre", "Bougie vanille"]);
    assert_eq!(search.json["totalItems"], 2);

    // _ est cherché tel quel, pas comme joker
    let underscore = admin.get("/admin/products?search=l_b").await;
    assert_eq!(designations(&underscore.json["items"]), ["Bol_bleu"]);
}

// --- Admin : édition -----------------------------------------------------------

#[sqlx::test]
async fn patch_updates_the_product_and_returns_it(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let id = admin.create_product("Bougie").await;
    let uri = format!("/admin/products/{id}");
    let expires = "2030-06-01T12:00:00Z";

    let response = admin
        .patch(
            &uri,
            json!({
                "slug": " bougie-ete ",
                "designation": " Bougie d'été ",
                "shortDescription": "Courte",
                "longDescription": "Longue",
                "metaTitle": "Titre",
                "metaDescription": "Description",
                "priceStandard": 1290,
                "priceDiscount": 990,
                "priceDiscountExpiresAt": expires,
            }),
        )
        .await;
    assert_eq!(response.status, StatusCode::OK, "{}", response.json);
    let product = &response.json;
    assert_eq!(product["slug"], "bougie-ete");
    assert_eq!(product["designation"], "Bougie d'été");
    assert_eq!(product["shortDescription"], "Courte");
    assert_eq!(product["longDescription"], "Longue");
    assert_eq!(product["metaTitle"], "Titre");
    assert_eq!(product["metaDescription"], "Description");
    assert_eq!(product["price"]["standard"], 1290);
    assert_eq!(product["price"]["discount"], 990);
    assert_eq!(product["price"]["discountExpiresAt"], "2030-06-01T12:00:00Z");
    assert_eq!(&admin.get(&uri).await.json, product);

    // null : remise retirée, date retirée ; le reste ne bouge pas
    let response = admin.patch(&uri, json!({ "priceDiscount": null, "priceDiscountExpiresAt": null })).await;
    assert_eq!(response.json["price"], json!({ "standard": 1290, "discount": null, "discountExpiresAt": null }));
    assert_eq!(response.json["designation"], "Bougie d'été");
}

#[sqlx::test]
async fn patch_rejects_invalid_values_without_saving_anything(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    admin.create_product("Vase").await;
    let id = admin.create_product("Bougie").await;
    let uri = format!("/admin/products/{id}");

    let cases = [
        (json!({ "slug": "vase" }), "slug", "Ce slug est déjà utilisé."),
        (json!({ "slug": "pas valide" }), "slug", "Uniquement des minuscules sans accent, des chiffres et des tirets."),
        (json!({ "designation": "" }), "designation", "Ce champ est obligatoire."),
        (json!({ "priceStandard": -1 }), "priceStandard", "Le prix doit être positif."),
        (json!({ "priceDiscount": -1 }), "priceDiscount", "Le prix doit être positif."),
        (json!({ "categoryIds": [Uuid::now_v7()] }), "categoryIds", "Catégorie introuvable."),
    ];
    for (body, field, message) in cases {
        let response = admin.patch(&uri, body.clone()).await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
        assert_eq!(response.json["violations"], json!([{ "field": field, "message": message }]), "{body}");
    }
    // Un patch mêlant un champ valide et un invalide n'enregistre rien
    let mixed = admin.patch(&uri, json!({ "designation": "Changée", "priceStandard": -1 })).await;
    assert_eq!(mixed.status, StatusCode::UNPROCESSABLE_ENTITY);
    let categories = admin.patch(&uri, json!({ "designation": "Changée", "categoryIds": [Uuid::now_v7()] })).await;
    assert_eq!(categories.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(admin.get(&uri).await.json["designation"], "Bougie");

    // Champ inconnu ou mal typé
    assert_eq!(admin.patch(&uri, json!({ "price": 10 })).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(admin.patch(&uri, json!({ "priceStandard": "12,90" })).await.status, StatusCode::UNPROCESSABLE_ENTITY);

    let unknown = admin.patch(&format!("/admin/products/{}", Uuid::now_v7()), json!({ "designation": "X" })).await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn categories_are_replaced_without_duplicates(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let bougies = admin.create_category("Bougies", None).await;
    let vases = admin.create_category("Vases", None).await;
    let id = admin.create_product("Bougie").await;
    let uri = format!("/admin/products/{id}");

    let response = admin.patch(&uri, json!({ "categoryIds": [bougies, bougies] })).await;
    assert_eq!(response.status, StatusCode::OK, "{}", response.json);
    assert_eq!(response.json["categoryIds"], json!([bougies]));

    let response = admin.patch(&uri, json!({ "categoryIds": [vases] })).await;
    assert_eq!(response.json["categoryIds"], json!([vases]));
    assert!(designations(&app.visitor().get("/categories/bougies/products").await.json["items"]).is_empty());

    let response = admin.patch(&uri, json!({ "categoryIds": [] })).await;
    assert_eq!(response.json["categoryIds"], json!([]));
    assert!(designations(&app.visitor().get("/categories/vases/products").await.json["items"]).is_empty());
}

// --- Admin : suppression -------------------------------------------------------

#[sqlx::test]
async fn delete_removes_the_product_everywhere(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let bougies = admin.create_category("Bougies", None).await;
    let id = admin.create_product_in("Bougie", &[&bougies], 1290).await;
    let uri = format!("/admin/products/{id}");

    assert_eq!(admin.delete(&uri).await.status, StatusCode::NO_CONTENT);
    assert_eq!(admin.get(&uri).await.status, StatusCode::NOT_FOUND);
    assert_eq!(admin.delete(&uri).await.status, StatusCode::NOT_FOUND);
    let visitor = app.visitor();
    assert_eq!(visitor.get("/products/bougie").await.status, StatusCode::NOT_FOUND);
    assert_eq!(visitor.get("/categories/bougies/products").await.json["items"], json!([]));
    // La catégorie, elle, reste
    assert_eq!(visitor.get("/categories/bougies").await.status, StatusCode::OK);
}
