//! Fixtures du catalogue (équivalent des DataFixtures Symfony).
//!
//!   cargo run --bin fixtures                     # 500 produits
//!   cargo run --bin fixtures -- --products 200000 # pour tester les perfs
//!
//! ⚠️ VIDE les tables du catalogue (categories, products, product_categories)
//! avant de les remplir. Crée (ou réinitialise) l'admin contact@kdo-shop.fr /
//! password. Les autres users et les commandes ne sont pas touchés.
//!
//! Génération déterministe (pas d'aléatoire) : mêmes données à chaque
//! lancement. Insertions en masse avec `UNNEST`, par paquets, dans une seule
//! transaction : quelques secondes même pour des centaines de milliers de
//! produits.

use std::collections::HashMap;

use argon2::{Argon2, password_hash::PasswordHasher};
use chrono::{Duration, Utc};
use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

/// Une catégorie de l'arbre. `product` = (nom, slug) des produits générés dans
/// les catégories feuilles ; None pour les catégories qui ont des enfants.
struct Node {
    designation: &'static str,
    slug: &'static str,
    product: Option<(&'static str, &'static str)>,
    children: &'static [Node],
}

const fn branch(designation: &'static str, slug: &'static str, children: &'static [Node]) -> Node {
    Node { designation, slug, product: None, children }
}

const fn leaf(
    designation: &'static str,
    slug: &'static str,
    product_name: &'static str,
    product_slug: &'static str,
) -> Node {
    Node { designation, slug, product: Some((product_name, product_slug)), children: &[] }
}

/// Arbre jusqu'à 4 niveaux, pour tester l'affichage des sous-catégories,
/// sous-sous-catégories, etc. "Gastronomie" est une racine sans enfant.
const TREE: &[Node] = &[
    branch("Maison", "maison", &[
        branch("Décoration", "decoration", &[
            branch("Bougies", "bougies", &[
                leaf("Bougies parfumées", "bougies-parfumees", "Bougie parfumée", "bougie-parfumee"),
                leaf("Bougies décoratives", "bougies-decoratives", "Bougie décorative", "bougie-decorative"),
            ]),
            leaf("Cadres photo", "cadres-photo", "Cadre photo", "cadre-photo"),
            leaf("Vases", "vases", "Vase", "vase"),
        ]),
        branch("Cuisine", "cuisine", &[
            leaf("Arts de la table", "arts-de-la-table", "Service de table", "service-de-table"),
            leaf("Ustensiles", "ustensiles", "Ustensile", "ustensile"),
        ]),
        leaf("Linge de maison", "linge-de-maison", "Plaid", "plaid"),
    ]),
    branch("Mode", "mode", &[
        branch("Bijoux", "bijoux", &[
            leaf("Colliers", "colliers", "Collier", "collier"),
            leaf("Bracelets", "bracelets", "Bracelet", "bracelet"),
            leaf("Boucles d'oreilles", "boucles-d-oreilles", "Boucles d'oreilles", "boucles-d-oreilles"),
        ]),
        branch("Accessoires", "accessoires", &[
            leaf("Sacs", "sacs", "Sac", "sac"),
            leaf("Écharpes", "echarpes", "Écharpe", "echarpe"),
        ]),
    ]),
    branch("Enfants", "enfants", &[
        branch("Jouets", "jouets", &[
            leaf("Jouets en bois", "jouets-en-bois", "Jouet en bois", "jouet-en-bois"),
            leaf("Peluches", "peluches", "Peluche", "peluche"),
            leaf("Jeux de société", "jeux-de-societe", "Jeu de société", "jeu-de-societe"),
        ]),
        leaf("Livres jeunesse", "livres-jeunesse", "Livre jeunesse", "livre-jeunesse"),
    ]),
    branch("Bien-être", "bien-etre", &[
        branch("Cosmétiques", "cosmetiques", &[
            leaf("Soins visage", "soins-visage", "Soin visage", "soin-visage"),
            leaf("Soins corps", "soins-corps", "Soin corps", "soin-corps"),
        ]),
        leaf("Thés et infusions", "thes-et-infusions", "Coffret de thé", "coffret-de-the"),
    ]),
    leaf("Gastronomie", "gastronomie", "Coffret gourmand", "coffret-gourmand"),
];

const ADJECTIVES: &[(&str, &str)] = &[
    ("classique", "classique"),
    ("élégant", "elegant"),
    ("vintage", "vintage"),
    ("artisanal", "artisanal"),
    ("premium", "premium"),
    ("nature", "nature"),
    ("coloré", "colore"),
    ("minimaliste", "minimaliste"),
];

const LOREM: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed non risus. \
Suspendisse lectus tortor, dignissim sit amet, adipiscing nec, ultricies sed, dolor. Cras \
elementum ultrices diam. Maecenas ligula massa, varius a, semper congue, euismod non, mi.";

const BATCH_SIZE: usize = 10_000;

/// Compte administrateur de dev (⚠️ mot de passe à ne jamais utiliser en production)
const ADMIN_EMAIL: &str = "contact@kdo-shop.fr";
const ADMIN_PASSWORD: &str = "password";

/// Catégorie aplatie, prête à insérer
struct FlatCategory {
    id: Uuid,
    parent_id: Option<Uuid>,
    node: &'static Node,
    /// Ids des ancêtres (du parent jusqu'à la racine)
    ancestors: Vec<Uuid>,
}

/// Aplatit l'arbre. `ancestors` = ids du parent jusqu'à la racine.
fn flatten(nodes: &'static [Node], ancestors: &[Uuid], out: &mut Vec<FlatCategory>) {
    for node in nodes {
        let id = Uuid::now_v7();
        out.push(FlatCategory {
            id,
            parent_id: ancestors.first().copied(),
            node,
            ancestors: ancestors.to_vec(),
        });
        let child_ancestors: Vec<Uuid> = std::iter::once(id).chain(ancestors.iter().copied()).collect();
        flatten(node.children, &child_ancestors, out);
    }
}

#[tokio::main]
async fn main() {
    let product_count: usize = std::env::args()
        .skip_while(|arg| arg != "--products")
        .nth(1)
        .map(|n| n.parse().expect("--products attend un nombre"))
        .unwrap_or(500);

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL manquante");
    let db = PgPoolOptions::new()
        .max_connections(1)
        .connect(&database_url)
        .await
        .expect("Connexion à PostgreSQL impossible");

    sqlx::migrate!().run(&db).await.expect("Échec des migrations");

    let mut tx = db.begin().await.expect("Transaction impossible");

    sqlx::query("TRUNCATE product_categories, products, categories")
        .execute(&mut *tx)
        .await
        .expect("Purge impossible");

    // --- Catégories --------------------------------------------------------
    let mut categories = Vec::new();
    flatten(TREE, &[], &mut categories);

    sqlx::query(
        "INSERT INTO categories
            (id, parent_id, slug, designation, short_description, long_description, meta_title, meta_description)
         SELECT * FROM UNNEST($1::uuid[], $2::uuid[], $3::text[], $4::text[], $5::text[], $6::text[], $7::text[], $8::text[])",
    )
    .bind(categories.iter().map(|c| c.id).collect::<Vec<_>>())
    .bind(categories.iter().map(|c| c.parent_id).collect::<Vec<_>>())
    .bind(categories.iter().map(|c| c.node.slug).collect::<Vec<_>>())
    .bind(categories.iter().map(|c| c.node.designation).collect::<Vec<_>>())
    .bind(categories.iter().map(|c| format!("Découvrez notre sélection : {}.", c.node.designation.to_lowercase())).collect::<Vec<_>>())
    .bind(categories.iter().map(|_| LOREM).collect::<Vec<_>>())
    .bind(categories.iter().map(|c| format!("{} — idées cadeaux", c.node.designation)).collect::<Vec<_>>())
    .bind(categories.iter().map(|c| format!("Toutes nos idées cadeaux {}.", c.node.designation.to_lowercase())).collect::<Vec<_>>())
    .execute(&mut *tx)
    .await
    .expect("Insertion des catégories impossible");

    let leaves: Vec<&FlatCategory> = categories.iter().filter(|c| c.node.product.is_some()).collect();

    // --- Produits ----------------------------------------------------------
    let now = Utc::now();
    let mut inserted = 0;
    while inserted < product_count {
        let end = (inserted + BATCH_SIZE).min(product_count);
        let range = inserted..end;

        let mut ids = Vec::with_capacity(range.len());
        let mut slugs = Vec::with_capacity(range.len());
        let mut designations = Vec::with_capacity(range.len());
        let mut short_descriptions = Vec::with_capacity(range.len());
        let mut meta_titles = Vec::with_capacity(range.len());
        let mut standards = Vec::with_capacity(range.len());
        let mut discounts: Vec<Option<i32>> = Vec::with_capacity(range.len());
        let mut expirations = Vec::with_capacity(range.len());
        // Liens produit ↔ catégorie (dédoublonnés) → hérité ou non
        let mut links: HashMap<(Uuid, Uuid), bool> = HashMap::new();
        let mut link = |category: &FlatCategory, product_id: Uuid| {
            // Lien direct vers la catégorie feuille (prioritaire sur un lien hérité)…
            links.insert((category.id, product_id), false);
            // …et liens hérités vers tous ses ancêtres : la liste d'une catégorie
            // parente montre ainsi aussi les produits de ses sous-catégories,
            // sans requête récursive à la lecture.
            for &ancestor in &category.ancestors {
                links.entry((ancestor, product_id)).or_insert(true);
            }
        };

        for i in range.clone() {
            let id = Uuid::now_v7();
            let leaf = leaves[i % leaves.len()];
            let (product_name, product_slug) = leaf.node.product.unwrap();
            let (adjective, adjective_slug) = ADJECTIVES[(i / leaves.len()) % ADJECTIVES.len()];
            let number = i + 1;

            ids.push(id);
            slugs.push(format!("{product_slug}-{adjective_slug}-{number}"));
            let designation = format!("{product_name} {adjective} n°{number}");
            short_descriptions.push(format!("{designation}, une idée cadeau qui fait plaisir."));
            meta_titles.push(format!("{designation} — idée cadeau"));
            designations.push(designation);

            // Prix entre 9,90 € et 99,90 €
            let standard = 990 + ((i * 1_370) % 9_000) as i32 / 100 * 100;
            standards.push(standard);
            // 1 produit sur 4 en promo (-20 %) : sans fin, en cours, ou expirée
            let (discount, expires_at) = match i % 12 {
                0 => (Some(standard * 80 / 100), None),
                4 => (Some(standard * 80 / 100), Some(now + Duration::days(30))),
                8 => (Some(standard * 80 / 100), Some(now - Duration::days(1))),
                _ => (None, None),
            };
            discounts.push(discount);
            expirations.push(expires_at);

            link(leaf, id);
            // 1 produit sur 10 dans une seconde catégorie (ManyToMany)
            if i % 10 == 0 {
                link(leaves[(i / 10 + 3) % leaves.len()], id);
            }
        }

        sqlx::query(
            "INSERT INTO products
                (id, slug, designation, short_description, long_description, meta_title, meta_description,
                 price_standard, price_discount, price_discount_expires_at)
             SELECT u.id, u.slug, u.designation, u.short_description, $5, u.meta_title, u.short_description,
                    u.standard, u.discount, u.expires_at
             FROM UNNEST($1::uuid[], $2::text[], $3::text[], $4::text[], $6::text[], $7::int[], $8::int[], $9::timestamptz[])
                  AS u(id, slug, designation, short_description, meta_title, standard, discount, expires_at)",
        )
        .bind(&ids)
        .bind(&slugs)
        .bind(&designations)
        .bind(&short_descriptions)
        .bind(LOREM)
        .bind(&meta_titles)
        .bind(&standards)
        .bind(&discounts)
        .bind(&expirations)
        .execute(&mut *tx)
        .await
        .expect("Insertion des produits impossible");

        let mut link_categories = Vec::with_capacity(links.len());
        let mut link_products = Vec::with_capacity(links.len());
        let mut link_inherited = Vec::with_capacity(links.len());
        for ((category_id, product_id), inherited) in links {
            link_categories.push(category_id);
            link_products.push(product_id);
            link_inherited.push(inherited);
        }
        sqlx::query(
            "INSERT INTO product_categories (category_id, product_id, inherited)
             SELECT * FROM UNNEST($1::uuid[], $2::uuid[], $3::bool[])",
        )
        .bind(&link_categories)
        .bind(&link_products)
        .bind(&link_inherited)
        .execute(&mut *tx)
        .await
        .expect("Insertion des liens produit/catégorie impossible");

        inserted = end;
    }

    // --- Utilisateur admin --------------------------------------------------
    // Créé s'il n'existe pas, sinon son mot de passe et ses rôles sont remis à zéro
    let password_hash = Argon2::default()
        .hash_password(ADMIN_PASSWORD.as_bytes())
        .expect("Hash du mot de passe impossible")
        .to_string();
    sqlx::query(
        "INSERT INTO users (email, password_hash, roles) VALUES ($1, $2, $3)
         ON CONFLICT (lower(email)) DO UPDATE
         SET password_hash = EXCLUDED.password_hash, roles = EXCLUDED.roles, updated_at = now()",
    )
    .bind(ADMIN_EMAIL)
    .bind(&password_hash)
    .bind(["ROLE_ADMIN"])
    .execute(&mut *tx)
    .await
    .expect("Création de l'utilisateur admin impossible");

    tx.commit().await.expect("Commit impossible");

    // Statistiques à jour pour le planificateur de requêtes après un gros import
    sqlx::query("ANALYZE categories, products, product_categories")
        .execute(&db)
        .await
        .expect("ANALYZE impossible");

    println!("{} catégories et {} produits créés", categories.len(), product_count);
    println!("Admin : {ADMIN_EMAIL} / {ADMIN_PASSWORD}");
}
