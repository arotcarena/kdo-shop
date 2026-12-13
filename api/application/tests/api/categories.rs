//! Catégories : menu, page catégorie, administration (création, édition,
//! déplacement dans l'arbre, suppression).

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{Client, TestApp};

fn designations(items: &Value) -> Vec<&str> {
    items.as_array().unwrap().iter().map(|item| item["designation"].as_str().unwrap()).collect()
}

/// Désignations des produits de la page catégorie `slug`
async fn products_of(client: &Client, slug: &str) -> Vec<String> {
    let response = client.get(&format!("/categories/{slug}/products")).await;
    assert_eq!(response.status, StatusCode::OK);
    designations(&response.json["items"]).into_iter().map(str::to_owned).collect()
}

// --- Site ----------------------------------------------------------------------

#[sqlx::test]
async fn menu_lists_every_category_flat_sorted_by_designation(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let maison = admin.create_category("Maison", None).await;
    admin.create_category("Bougies", Some(&maison)).await;
    admin.create_category("Art", None).await;

    let response = app.visitor().get("/categories").await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(designations(&response.json), ["Art", "Bougies", "Maison"]);
    let bougies = &response.json[1];
    assert_eq!(bougies["parentId"], maison.as_str());
    assert_eq!(bougies["slug"], "bougies");
    assert!(response.json[0]["parentId"].is_null());
}

#[sqlx::test]
async fn category_page_has_its_parent_and_sorted_children(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let maison = admin.create_category("Maison", None).await;
    admin.create_category("Vases", Some(&maison)).await;
    admin.create_category("Bougies", Some(&maison)).await;

    let visitor = app.visitor();
    let page = visitor.get("/categories/maison").await;
    assert_eq!(page.status, StatusCode::OK);
    assert_eq!(page.json["designation"], "Maison");
    assert!(page.json["parent"].is_null());
    assert_eq!(
        page.json["children"],
        json!([
            { "slug": "bougies", "designation": "Bougies", "smallPicture": null },
            { "slug": "vases", "designation": "Vases", "smallPicture": null },
        ])
    );
    for field in ["shortDescription", "longDescription", "metaTitle", "metaDescription", "createdAt", "updatedAt"] {
        assert!(page.json[field].is_string(), "{field}");
    }

    let child = visitor.get("/categories/bougies").await;
    assert_eq!(child.json["parent"], json!({ "slug": "maison", "designation": "Maison" }));
    assert_eq!(child.json["children"], json!([]));
}

#[sqlx::test]
async fn unknown_category_is_a_404(db: PgPool) {
    let app = TestApp::new(db);
    assert_eq!(app.visitor().get("/categories/inconnue").await.status, StatusCode::NOT_FOUND);
}

// --- Admin : création ------------------------------------------------------------

#[sqlx::test]
async fn create_derives_a_unique_slug_from_the_designation(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let first = admin.create_category("  Bougies parfumées  ", None).await;
    let second = admin.create_category("Bougies parfumées", None).await;

    let first = admin.get(&format!("/admin/categories/{first}")).await.json;
    assert_eq!(first["slug"], "bougies-parfumees");
    assert_eq!(first["designation"], "Bougies parfumées");
    assert_eq!(first["metaTitle"], "Bougies parfumées");
    assert!(first["parentId"].is_null());

    let second_slug = admin.slug_of(&format!("/admin/categories/{second}")).await;
    assert!(second_slug.starts_with("bougies-parfumees-"), "{second_slug}");
}

#[sqlx::test]
async fn create_validates_the_designation_and_the_parent(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;

    let blank = admin.post("/admin/categories", json!({ "designation": "   " })).await;
    assert_eq!(blank.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(blank.json["violations"][0]["field"], "designation");

    let orphan = admin.post("/admin/categories", json!({ "designation": "X", "parentId": Uuid::now_v7() })).await;
    assert_eq!(orphan.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(orphan.json["violations"][0], json!({ "field": "parentId", "message": "Catégorie parente introuvable." }));
}

// --- Admin : liste -------------------------------------------------------------

#[sqlx::test]
async fn admin_list_is_sorted_searchable_and_paginated(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let maison = admin.create_category("Maison", None).await;
    for name in ["Bougies", "Bouquets", "Vases", "Art"] {
        admin.create_category(name, Some(&maison)).await;
    }

    let page = admin.get("/admin/categories?page=2&itemsPerPage=2").await;
    assert_eq!(page.json["totalItems"], 5);
    assert_eq!(designations(&page.json["items"]), ["Bouquets", "Maison"]);
    assert_eq!(page.json["items"][0]["parentDesignation"], "Maison");
    assert!(page.json["items"][1]["parentDesignation"].is_null());

    let search = admin.get("/admin/categories?search=BOU").await;
    assert_eq!(designations(&search.json["items"]), ["Bougies", "Bouquets"]);
    assert_eq!(search.json["totalItems"], 2);

    // % est cherché tel quel, pas comme joker
    let joker = admin.get("/admin/categories?search=%25").await;
    assert_eq!(joker.json["totalItems"], 0);
}

// --- Admin : édition -----------------------------------------------------------

#[sqlx::test]
async fn patch_updates_only_the_fields_sent(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let id = admin.create_category("Maison", None).await;
    let uri = format!("/admin/categories/{id}");

    let response = admin
        .patch(&uri, json!({ "designation": "  Maison & jardin ", "shortDescription": "Tout pour la maison" }))
        .await;
    assert_eq!(response.status, StatusCode::OK, "{}", response.json);
    assert_eq!(response.json["designation"], "Maison & jardin");
    assert_eq!(response.json["shortDescription"], "Tout pour la maison");
    // Le slug ne suit pas la désignation : l'adresse de la page ne change pas toute seule
    assert_eq!(response.json["slug"], "maison");

    let response = admin.patch(&uri, json!({ "slug": "maison-jardin" })).await;
    assert_eq!(response.json["slug"], "maison-jardin");
    assert_eq!(app.visitor().get("/categories/maison-jardin").await.json["designation"], "Maison & jardin");
    assert_eq!(app.visitor().get("/categories/maison").await.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn patch_rejects_invalid_values(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    admin.create_category("Art", None).await;
    let id = admin.create_category("Maison", None).await;
    let uri = format!("/admin/categories/{id}");

    let violation = |response: &crate::support::TestResponse| {
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", response.json);
        response.json["violations"][0]["field"].as_str().unwrap().to_owned()
    };
    assert_eq!(violation(&admin.patch(&uri, json!({ "slug": "art" })).await), "slug");
    assert_eq!(violation(&admin.patch(&uri, json!({ "slug": "Pas valide" })).await), "slug");
    assert_eq!(violation(&admin.patch(&uri, json!({ "designation": "" })).await), "designation");
    assert_eq!(violation(&admin.patch(&uri, json!({ "metaTitle": "a".repeat(256) })).await), "metaTitle");
    assert_eq!(violation(&admin.patch(&uri, json!({ "parentId": Uuid::now_v7() })).await), "parentId");
    // Champ inconnu : refusé, pas ignoré
    assert_eq!(admin.patch(&uri, json!({ "parent": null })).await.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Rien n'a changé
    assert_eq!(admin.slug_of(&uri).await, "maison");
    let unknown = admin.patch(&format!("/admin/categories/{}", Uuid::now_v7()), json!({ "designation": "X" })).await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn a_category_cannot_be_moved_into_its_own_branch(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let maison = admin.create_category("Maison", None).await;
    let deco = admin.create_category("Décoration", Some(&maison)).await;
    let bougies = admin.create_category("Bougies", Some(&deco)).await;
    let uri = format!("/admin/categories/{maison}");

    for parent in [&maison, &deco, &bougies] {
        let response = admin.patch(&uri, json!({ "parentId": parent })).await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", response.json);
        assert_eq!(response.json["violations"][0]["field"], "parentId");
    }
    assert!(admin.get(&uri).await.json["parentId"].is_null());
}

/// Un produit apparaît dans sa catégorie et dans toutes ses catégories
/// parentes : déplacer une catégorie déplace ses produits.
#[sqlx::test]
async fn moving_a_category_moves_its_products_to_the_new_ancestors(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let maison = admin.create_category("Maison", None).await;
    let deco = admin.create_category("Décoration", Some(&maison)).await;
    let bougies = admin.create_category("Bougies", Some(&deco)).await;
    let cadeaux = admin.create_category("Cadeaux", None).await;
    let product = admin.create_product_in("Bougie vanille", &[&bougies], 1290).await;

    let visitor = app.visitor();
    for slug in ["maison", "decoration", "bougies"] {
        assert_eq!(products_of(&visitor, slug).await, ["Bougie vanille"], "{slug}");
    }
    assert!(products_of(&visitor, "cadeaux").await.is_empty());

    // Décoration (et donc Bougies) passe de Maison à Cadeaux
    let moved = admin.patch(&format!("/admin/categories/{deco}"), json!({ "parentId": cadeaux })).await;
    assert_eq!(moved.status, StatusCode::OK, "{}", moved.json);
    assert_eq!(moved.json["parentId"], cadeaux.as_str());
    assert!(products_of(&visitor, "maison").await.is_empty());
    for slug in ["cadeaux", "decoration", "bougies"] {
        assert_eq!(products_of(&visitor, slug).await, ["Bougie vanille"], "{slug}");
    }

    // Décoration devient une racine
    admin.patch(&format!("/admin/categories/{deco}"), json!({ "parentId": null })).await;
    assert!(products_of(&visitor, "cadeaux").await.is_empty());
    assert_eq!(products_of(&visitor, "decoration").await, ["Bougie vanille"]);

    // L'admin ne voit toujours que la catégorie choisie
    let product = admin.get(&format!("/admin/products/{product}")).await;
    assert_eq!(product.json["categoryIds"], json!([bougies]));
}

// --- Admin : suppression -------------------------------------------------------

#[sqlx::test]
async fn a_category_with_subcategories_cannot_be_deleted(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let maison = admin.create_category("Maison", None).await;
    admin.create_category("Bougies", Some(&maison)).await;

    let response = admin.delete(&format!("/admin/categories/{maison}")).await;
    assert_eq!(response.status, StatusCode::CONFLICT);
    assert_eq!(
        response.json["error"],
        "Cette catégorie a des sous-catégories : supprimez-les ou déplacez-les d'abord."
    );
    assert_eq!(admin.get(&format!("/admin/categories/{maison}")).await.status, StatusCode::OK);
}

#[sqlx::test]
async fn deleting_a_category_keeps_its_products_but_unlinks_them(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let maison = admin.create_category("Maison", None).await;
    let bougies = admin.create_category("Bougies", Some(&maison)).await;
    let vases = admin.create_category("Vases", Some(&maison)).await;
    let product = admin.create_product_in("Bougie vase", &[&bougies, &vases], 1290).await;

    let response = admin.delete(&format!("/admin/categories/{bougies}")).await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
    assert_eq!(admin.get(&format!("/admin/categories/{bougies}")).await.status, StatusCode::NOT_FOUND);
    assert_eq!(admin.delete(&format!("/admin/categories/{bougies}")).await.status, StatusCode::NOT_FOUND);

    let product = admin.get(&format!("/admin/products/{product}")).await;
    assert_eq!(product.json["categoryIds"], json!([vases]));
    // Toujours dans Maison, par Vases
    assert_eq!(products_of(&app.visitor(), "maison").await, ["Bougie vase"]);

    // Plus aucune catégorie : il disparaît aussi de Maison
    admin.delete(&format!("/admin/categories/{vases}")).await;
    assert!(products_of(&app.visitor(), "maison").await.is_empty());
    assert_eq!(app.visitor().get("/products/bougie-vase").await.status, StatusCode::OK);
}
