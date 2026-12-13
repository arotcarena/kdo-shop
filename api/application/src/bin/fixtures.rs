//! Fixtures du catalogue (équivalent des DataFixtures Symfony).
//!
//!   cargo run --bin fixtures                             # 500 produits
//!   cargo run --bin fixtures -- --products 200000         # pour tester les perfs
//!   cargo run --bin fixtures -- --product-pictures 500    # photos pour 500 produits (100 par défaut)
//!
//! ⚠️ VIDE les tables du catalogue (categories, products, product_categories,
//! pictures) et le dossier des photos (MEDIA_DIR) avant de les remplir. Crée
//! (ou réinitialise) l'admin contact@kdo-shop.fr / password. Les autres users
//! et les commandes ne sont pas touchés.
//!
//! Photos : des dégradés générés, passés par le même pipeline que les uploads
//! de l'admin (`api::media`) : c'est aussi l'exemple d'un import automatisé.
//!
//! Génération déterministe (pas d'aléatoire) : mêmes données à chaque
//! lancement. Insertions en masse avec `UNNEST`, par paquets, dans une seule
//! transaction : quelques secondes même pour des centaines de milliers de
//! produits.

use std::collections::HashMap;

use api::pictures::presets;
use argon2::{Argon2, password_hash::PasswordHasher};
use chrono::{Duration, Utc};
use media::{
    Media, Size, Source, Upload,
    image::{DynamicImage, Rgb, RgbImage},
};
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

/// Valeur numérique d'un argument `--nom <n>`
fn arg(name: &str, default: usize) -> usize {
    std::env::args()
        .skip_while(|arg| arg != name)
        .nth(1)
        .map(|n| n.parse().unwrap_or_else(|_| panic!("{name} attend un nombre")))
        .unwrap_or(default)
}

/// Photo générée : un dégradé de couleur et un disque, différents selon `seed`.
/// Générée en petit (1/8 du format final : ce binaire n'est pas optimisé en
/// dev), puis agrandie par le pipeline (optimisé) comme une vraie photo.
fn generated_picture(seed: usize, size: Size) -> DynamicImage {
    let size = Size::new(size.width.div_ceil(8), size.height.div_ceil(8));
    let hue = (seed * 47 % 360) as f32;
    let [from, to] = [hsl(hue, 0.55, 0.62), hsl(hue + 50.0, 0.6, 0.35)];
    let (width, height) = (size.width as f32, size.height as f32);
    let radius = width.min(height) * 0.28;
    DynamicImage::ImageRgb8(RgbImage::from_fn(size.width, size.height, |x, y| {
        let (x, y) = (x as f32, y as f32);
        let t = (x + y) / (width + height);
        let inside = (x - width * 0.6).hypot(y - height * 0.45) < radius;
        Rgb(std::array::from_fn(|c| {
            let value = from[c] * (1.0 - t) + to[c] * t;
            (if inside { value * 0.6 + 255.0 * 0.4 } else { value }) as u8
        }))
    }))
}

fn hsl(hue: f32, saturation: f32, lightness: f32) -> [f32; 3] {
    let a = saturation * lightness.min(1.0 - lightness);
    std::array::from_fn(|i| {
        let k = ([0.0, 8.0, 4.0][i] + hue / 30.0) % 12.0;
        255.0 * (lightness - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0))
    })
}

/// Une photo à générer et enregistrer
struct PictureJob {
    id: Uuid,
    product_id: Option<Uuid>,
    position: i32,
    name: String,
    alt: String,
    directory: Vec<String>,
    size: Size,
    filters: &'static [media::Filter],
    seed: usize,
}

/// Génère et enregistre les photos en parallèle (un cœur par photo, via le
/// pool de `Media`), puis les insère en base en une requête.
async fn create_pictures(media: &Media, tx: &mut sqlx::PgConnection, jobs: Vec<PictureJob>) {
    let tasks: Vec<_> = jobs
        .iter()
        .map(|job| {
            let media = media.clone();
            let (seed, size, filters) = (job.seed, job.size, job.filters);
            let (original_name, directory) = (format!("{}.jpg", job.name), job.directory.clone());
            tokio::spawn(async move {
                let image = tokio::task::spawn_blocking(move || generated_picture(seed, size)).await.unwrap();
                media.store(Upload { source: Source::Image(image), original_name, directory, size, filters }).await
            })
        })
        .collect();
    let mut files = Vec::with_capacity(jobs.len());
    let mut sizes = Vec::with_capacity(jobs.len());
    for task in tasks {
        let stored = task.await.unwrap().expect("Traitement d'une photo impossible");
        files.push(stored.file);
        sizes.push(stored.size as i32);
    }

    sqlx::query(
        "INSERT INTO pictures (id, product_id, name, alt, file, size, position)
         SELECT * FROM UNNEST($1::uuid[], $2::uuid[], $3::text[], $4::text[], $5::text[], $6::int[], $7::int[])",
    )
    .bind(jobs.iter().map(|j| j.id).collect::<Vec<_>>())
    .bind(jobs.iter().map(|j| j.product_id).collect::<Vec<_>>())
    .bind(jobs.iter().map(|j| format!("{}.jpg", j.name)).collect::<Vec<_>>())
    .bind(jobs.iter().map(|j| j.alt.as_str()).collect::<Vec<_>>())
    .bind(&files)
    .bind(&sizes)
    .bind(jobs.iter().map(|j| j.position).collect::<Vec<_>>())
    .execute(&mut *tx)
    .await
    .expect("Insertion des photos impossible");
}

#[tokio::main]
async fn main() {
    let product_count = arg("--products", 500);
    let product_picture_count = arg("--product-pictures", 100).min(product_count);
    let started = std::time::Instant::now();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL manquante");
    let db = PgPoolOptions::new()
        .max_connections(1)
        .connect(&database_url)
        .await
        .expect("Connexion à PostgreSQL impossible");

    sqlx::migrate!().run(&db).await.expect("Échec des migrations");

    let mut tx = db.begin().await.expect("Transaction impossible");

    sqlx::query("TRUNCATE product_categories, products, categories, pictures")
        .execute(&mut *tx)
        .await
        .expect("Purge impossible");

    // Les fichiers des photos supprimées
    let media = presets::media(std::env::var("MEDIA_DIR").unwrap_or_else(|_| "media".into()));
    for dir in ["pictures", "cache"] {
        match std::fs::remove_dir_all(media.root().join(dir)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => panic!("Purge des photos impossible : {error}"),
            _ => {}
        }
    }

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

    // Dossier des photos d'une catégorie : les slugs de la racine jusqu'à elle
    let slug_of: HashMap<Uuid, &str> = categories.iter().map(|c| (c.id, c.node.slug)).collect();
    let directory_of = |category: &FlatCategory| -> Vec<String> {
        category.ancestors.iter().rev().map(|id| slug_of[id].to_owned()).chain([category.node.slug.to_owned()]).collect()
    };
    let mut picture_jobs = Vec::new();
    // Petite et grande photo de chaque catégorie
    for (index, category) in categories.iter().enumerate() {
        for (slot, size) in [("small", presets::CATEGORY_SMALL), ("large", presets::CATEGORY_LARGE)] {
            picture_jobs.push(PictureJob {
                id: Uuid::now_v7(),
                product_id: None,
                position: 1,
                name: format!("{}-{slot}", category.node.slug),
                alt: category.node.designation.to_owned(),
                directory: directory_of(category),
                size,
                filters: &[],
                seed: index * 7 + if slot == "small" { 0 } else { 3 },
            });
        }
    }
    let category_picture_ids: Vec<(Uuid, Uuid, Uuid)> = categories
        .iter()
        .enumerate()
        .map(|(index, c)| (c.id, picture_jobs[index * 2].id, picture_jobs[index * 2 + 1].id))
        .collect();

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
            let slug = format!("{product_slug}-{adjective_slug}-{number}");
            let designation = format!("{product_name} {adjective} n°{number}");
            // 1 à 3 photos pour les premiers produits
            if i < product_picture_count {
                for position in 1..=(i % 3 + 1) as i32 {
                    picture_jobs.push(PictureJob {
                        id: Uuid::now_v7(),
                        product_id: Some(id),
                        position,
                        name: format!("{slug}-{position}"),
                        alt: designation.clone(),
                        directory: directory_of(leaf),
                        size: presets::PRODUCT,
                        filters: presets::PRODUCT_FILTERS,
                        seed: i * 3 + position as usize,
                    });
                }
            }
            slugs.push(slug);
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

    // --- Photos ---------------------------------------------------------------
    let picture_count = picture_jobs.len();
    create_pictures(&media, &mut tx, picture_jobs).await;
    sqlx::query(
        "UPDATE categories c SET small_picture_id = u.small, large_picture_id = u.large
         FROM UNNEST($1::uuid[], $2::uuid[], $3::uuid[]) AS u(id, small, large)
         WHERE c.id = u.id",
    )
    .bind(category_picture_ids.iter().map(|ids| ids.0).collect::<Vec<_>>())
    .bind(category_picture_ids.iter().map(|ids| ids.1).collect::<Vec<_>>())
    .bind(category_picture_ids.iter().map(|ids| ids.2).collect::<Vec<_>>())
    .execute(&mut *tx)
    .await
    .expect("Photos des catégories impossibles");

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
    sqlx::query("ANALYZE categories, products, product_categories, pictures")
        .execute(&db)
        .await
        .expect("ANALYZE impossible");

    println!(
        "{} catégories, {} produits et {} photos créés en {:.1?}",
        categories.len(),
        product_count,
        picture_count,
        started.elapsed()
    );
    println!("Admin : {ADMIN_EMAIL} / {ADMIN_PASSWORD}");
}
