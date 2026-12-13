# rust-shop

Application e-commerce avec une API en Rust.

## Objectif : une app ultra performante

Le but est d'obtenir une application **vraiment très performante**. Elle doit
rester rapide avec des centaines de milliers de lignes en base, puis bien
au-delà, et avec de nombreuses relations entre les données (produits,
catégories, commandes, lignes de commande…).

Ce critère guide les choix techniques :

- **Rust** pour l'API : c'est un langage compilé, sans ramasse-miettes, avec une
  consommation mémoire faible et des temps de réponse stables.
- **Async de bout en bout** (tokio, axum, sqlx) : un seul processus gère des
  milliers de connexions simultanées sans créer un thread par requête.
- Les performances se jouent surtout **dans la base et dans la façon de
  l'interroger**, bien plus que dans le choix d'une bibliothèque. Voir les
  [règles de performance](#règles-de-performance).
- **Côté front : un maximum de HTML statique servi depuis le cache**, et le
  moins de JavaScript possible envoyé au navigateur.

> **Règle absolue** : ne jamais faire un choix technique qui nuirait, même un
> peu, à la performance de l'application. En cas de doute, on mesure.

## Statut des différentes parties

| Partie  | Statut                                                                                                                                                                      |
| ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `api/`  | **Base définitive.** On la construit proprement pour la réutiliser telle quelle. Modèle de données complet (catalogue + photos + commandes + users), routes du catalogue, authentification, routes d'administration, upload et traitement des photos, fixtures. |
| `front/` | Front **Next.js** (App Router, TypeScript). Site public : accueil, menu des catégories, pages catégorie et produit. Admin (`/kfp-admin`) : produits et catégories. |

## Périmètre actuel et suite

Fait :

- Page d'accueil (titre « Accueil », vide pour l'instant).
- Menu des catégories : header sur desktop, drawer sur mobile (voir
  [Menu des catégories](#menu-des-catégories)).
- Page **category_show** (`/categorie/{slug}`) : infos de la catégorie, ses
  sous-catégories, ses produits en cards (bouton « Voir plus »).
- Page **product_show** (`/produit/{slug}`) : infos du produit, prix, catégories.
- **Authentification** par email + mot de passe (voir
  [Authentification](#authentification)).
- **Administration** (`/kfp-admin`, connexion sur `/login`) : pages Produits et
  Catégories (liste avec recherche et pagination, création, édition,
  suppression). Voir [Admin](#admin-kfp-admin).
- **Photos** des produits (plusieurs, ordonnées) et des catégories (petite et
  grande) : upload dans l'admin, conversion en WebP, redimensionnement,
  compression sous 100 Ko, vignettes. Voir [Photos](#photos).

Volontairement pas encore fait (prévu plus tard) : filtres, panier, checkout,
gestion des users dans l'admin (profil, changement de mot de passe, mot de
passe oublié), refresh token, saisie du texte alternatif des photos dans
l'admin (l'API l'accepte déjà à l'upload).

Le design reste **volontairement minimal** : cards très simples pour les
listings, et pour les pages show un affichage brut des champs.

## Structure du projet

```
rust-shop/
├── compose.yaml        # Les services Docker de dev (api, database, front)
├── compose.test.yaml   # L'environnement de TEST (base, api, front, Playwright, k6), versionné
├── .env.test           # Variables de l'environnement de test, versionné (aucun secret)
├── Makefile            # Point d'entrée des tests : `make help`
├── .github/workflows/  # CI (tests.yml) et déploiement manuel (autodeploy.yml)
├── CLAUDE.md           # Instructions permanentes des agents IA (dont les règles de tests)
├── .env                # TOUTES les variables d'environnement (UID/GID, Postgres, RUST_LOG, CORS, URLs de l'API…), non versionné
├── bash_aliases.sh     # Raccourcis pour lancer les commandes dans les conteneurs
├── e2e/                # Tests E2E (Playwright) : toute l'application, depuis un navigateur
├── perf/               # Tests de charge (k6)
├── media/              # Fichiers uploadés (photos…) et vignettes, monté dans /app/media de l'api, non versionné
├── api/
│   ├── Dockerfile      # Image de dev Rust
│   ├── Dockerfile.prod # Image de prod (binaire release seul)
│   └── application/    # Le projet Cargo (monté dans /app dans le conteneur)
│       └── crates/media/  # Crate interne : traitement et stockage des photos, sans code métier
└── front/
    ├── Dockerfile      # Image de dev Node + pnpm
    ├── Dockerfile.prod # Image de prod (next build)
    └── application/    # Le projet Next.js (monté dans /app dans le conteneur)
```

Chaque partie suit le même schéma : un `Dockerfile` à la racine du dossier et le
code dans `application/`. Seul `application/` est monté dans le conteneur, ce
qui garde le code séparé de la configuration Docker.

**Les fichiers uploadés sont hors du code**, dans `media/` à la racine. Le
même dossier est monté dans le conteneur de l'api en dev et en prod : en
prod, il survit ainsi aux déploiements (le code est remplacé, les photos
restent). Il est à sauvegarder, sauf `media/cache/` qui se régénère.

## Environnement de dev (Docker)

Tout tourne dans Docker : rien à installer sur la machine hôte à part Docker.

### Principes communs aux services

- **Le code est monté depuis l'hôte (bind mount)** : tu édites les fichiers
  normalement et le conteneur voit les changements immédiatement.
- **`command: sleep infinity`** : le conteneur reste allumé sans rien lancer. On
  exécute soi-même les commandes (`cargo run`, `pnpm dev`…) dans le conteneur.
  On garde ainsi la main sur ce qui tourne, comme en local.
- **`init: true`** : un mini-processus init rend l'arrêt (`docker compose down`)
  immédiat.
- **Même UID/GID que l'hôte** (`USER_UID` / `USER_GID` dans `.env`) : les
  fichiers créés par le conteneur (Cargo.lock, node_modules…) appartiennent à
  ton utilisateur, et non à root.
- **Volumes nommés pour les caches** : les dépendances téléchargées et les
  artefacts de compilation survivent à la recréation des conteneurs.

### Service `api` (Rust)

- Image `rust:1-slim` (toolchain stable officielle), plus **Clippy** (`rustup component add clippy` dans le Dockerfile).
- `CARGO_TARGET_DIR=/cargo-target` : la compilation se fait **hors du bind
  mount**, dans un volume nommé (`api-target`). C'est plus rapide et le dossier
  du code reste propre.
- `api-cargo-registry` : un volume qui sert de cache des crates téléchargées.
- `./media` → `/app/media` (bind mount ; chemin fixé dans `src/config.rs`) :
  les fichiers uploadés, hors du code, comme en prod. Monté à l'intérieur du
  bind mount `/app`, Docker crée pour cela un dossier vide
  `api/application/media/` sur l'hôte (point de montage, ignoré par git).
- Port **8080**. On a retenu 8080 parce que c'est le port courant d'un backend
  et qu'il ne provoque pas de conflit avec les outils JS, qui utilisent souvent
  3000.
- Le serveur doit écouter sur **`0.0.0.0`** et non sur `127.0.0.1`. Le port
  publié par Docker arrive sur l'interface réseau du conteneur, pas sur son
  `localhost`.
- `depends_on` avec `condition: service_healthy` : l'api ne démarre qu'une fois
  Postgres prêt à accepter des connexions.

### Service `database` (PostgreSQL)

- Image officielle `postgres:18`.
- **Tous les identifiants sont dans `.env`** (`POSTGRES_USER`,
  `POSTGRES_PASSWORD`, `POSTGRES_DB`). `compose.yaml` ne fait que les lire avec
  `${...}` : aucun secret n'est écrit en dur.
- `DATABASE_URL` (dans `.env`) : l'URL de connexion utilisée par l'api et par
  sqlx. L'hôte est `database`, le nom du service, car les conteneurs se joignent
  entre eux par leur nom de service.
- Volume nommé **`database-data`**, monté sur `/var/lib/postgresql` : les
  données survivent à la recréation du conteneur. Depuis Postgres 18, on monte
  ce dossier et non plus `.../data`.
- Les identifiants ne sont appliqués qu'**au premier démarrage**, quand le
  volume est vide. Pour les changer ensuite, il faut `docker compose down -v`,
  ce qui **efface les données**.
- Un **healthcheck** (`pg_isready`) indique quand Postgres est réellement prêt.
  C'est sur lui que s'appuie le `depends_on` de l'api.
- Port **5432** publié sur l'hôte, pour s'y connecter avec un client SQL
  (DBeaver, psql…).

### Service `front` (Next.js)

- Image `node:24-slim`. L'utilisateur `node` de l'image reçoit l'UID/GID de
  l'hôte.
- **pnpm** comme package manager. Il est installé via corepack, l'outil fourni
  avec Node. Le binaire natif de pnpm est téléchargé dès le build pour ne pas
  être retéléchargé à chaque recréation du conteneur.
- `front-pnpm-store` : un volume qui sert de cache des paquets pnpm.
- **Next.js 16** avec l'App Router, TypeScript et Turbopack, généré par
  `create-next-app`. Le code est dans `src/` (voir [Front](#front-nextjs)).
- Port **3000**, le port par défaut de Next.js. `next dev` écoute déjà sur
  `0.0.0.0`, ce qui est nécessaire dans Docker pour la même raison que l'API.
- `next.config.ts` active `cacheComponents` et `partialPrefetching` (réglages
  par défaut du générateur).
- **Tailwind CSS v4**, chargé par Turbopack via `@tailwindcss/turbopack` (règle
  `turbopack.rules` de `next.config.ts`) et `@import "tailwindcss";` en tête de
  `src/app/globals.css`. Pas de `tailwind.config.js` : la v4 se configure
  directement en CSS (`@theme`).
- `AGENTS.md` est écrit par `next dev` (consignes pour les agents IA). On le
  versionne tel quel.

### Commandes

```bash
source bash_aliases.sh   # charge les alias ci-dessous

istart                   # conteneurs + API (arrière-plan) + front (pnpm dev, premier plan)
iapi                     # relance l'API (après une modification du code Rust)
iapilogs                 # suit les logs de l'API lancée en arrière-plan
icargo <cmd>             # cargo dans le conteneur api   (ex : icargo run --bin fixtures)
iclippy                  # Clippy (linter Rust) sur toute l'API, tests compris
make help                # Les commandes de tests (voir Tests)
ipnpm <cmd>              # pnpm dans le conteneur front  (ex : ipnpm dev)
```

- API : lancée par `istart` (ou `iapi`) → http://localhost:8080. Elle tourne
  en arrière-plan dans le conteneur `api`, logs avec `iapilogs`. Le code Rust
  n'est pas recompilé automatiquement : après une modification, `iapi`.
  Pour la lancer au premier plan à la place (`icargo run`), faire d'abord
  `docker compose restart api`, sinon le port 8080 est déjà pris.
- Fixtures : `icargo run --bin fixtures` (voir [Fixtures](#fixtures))
- Front : `ipnpm dev` → http://localhost:3000
- Admin : http://localhost:3000/kfp-admin (`contact@kdo-shop.fr` / `password`
  après les fixtures)
- Base : `localhost:5432` depuis l'hôte, `database:5432` depuis les conteneurs

> L'API doit tourner pour que le front affiche quelque chose, **y compris
> pendant `ipnpm build`** : le build prérend les pages à partir de l'API.

### Variables d'environnement

| Variable              | Service | Défaut                  | Rôle                                                                     |
| --------------------- | ------- | ----------------------- | ------------------------------------------------------------------------ |
| `DATABASE_URL`        | api     | (dans `.env`)           | Connexion à Postgres                                                      |
| `RUST_LOG`            | api     | `info`                  | Niveau de logs                                                            |
| `CORS_ORIGINS`        | api     | `http://localhost:3000` | Origines autorisées à appeler l'API depuis le navigateur (séparées par `,`) |
| `JWT_SECRET`          | api + front | **obligatoire**     | Secret de signature des tokens (HS256, 32 caractères min.). L'API signe et vérifie ; le serveur Next vérifie (proxy de l'admin, server actions). Générer avec `openssl rand -hex 32`. |
| `API_URL`             | front   | `http://api:8080`       | API vue **depuis le serveur Next** (réseau Docker interne)                |
| `NEXT_PUBLIC_API_URL` | front   | `http://localhost:8080` | API vue **depuis le navigateur**                                          |

**Ce qui est identique dans tous les environnements n'est pas une variable
d'environnement** : c'est une constante versionnée de `src/config.rs`
(≈ `config/*.yaml` de Symfony), vérifiée à la compilation. Ex. :
`MEDIA_DIR = "/app/media"`, le dossier des fichiers uploadés dans le
conteneur (seul le dossier de l'hôte monté dessus change).

**Toutes les variables d'environnement sont dans le `.env` à la racine du
projet**, chargé dans les services `api` et `front` par `env_file: .env` dans
`compose.yaml`. On n'écrit aucune variable dans `compose.yaml` lui-même. Après
une modification du `.env`, recréer les conteneurs avec `docker compose up -d`.

`NEXT_PUBLIC_API_URL` est inscrite dans le JS envoyé au navigateur **au moment
du build** (`next build`) : il faut rebuilder le front après l'avoir changée.

## Stack de l'API

| Brique      | Rôle                                                                                                                                                                                                  |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **axum**    | Framework web (routes, handlers, extracteurs). Maintenu par l'équipe tokio.                                                                                                                            |
| **Clippy** | Linter officiel de Rust (≈ ESLint / PHPStan), installé dans l'image de dev. `iclippy` doit passer sans avertissement. Un avertissement qu'on choisit d'ignorer l'est localement (`#[allow(clippy::…)]`), avec la raison en commentaire. |
| **tokio**   | Runtime async : exécute les `async fn`, fournit les I/O réseau. Indispensable à axum. `#[tokio::main]` démarre le runtime.                                                                              |
| **sqlx**    | Accès à la base en **SQL écrit à la main**, async. Pool de connexions et migrations intégrés.                                                                                                       |
| **PostgreSQL** | Base de données. Elle gère sans difficulté des dizaines de millions de lignes avec de bons index.                                                                                     |
| **serde / serde_json** | Conversion structs Rust ↔ JSON (`#[derive(Serialize, Deserialize)]`), utilisée par le type `Json` d'axum. Le code est généré à la compilation, ce qui rend la conversion très rapide. |
| **uuid / chrono** | Types Rust pour les colonnes `UUID` et `TIMESTAMPTZ` (features `uuid` et `chrono` de sqlx).                                                                                      |
| **tracing** | Logs structurés. Le niveau est piloté par `RUST_LOG` dans `.env` (`info` par défaut).                                                                                                          |
| **tower-http** | Middlewares HTTP : **CORS** (le navigateur appelle l'API directement), `ServeDir` (service des photos) et `Cache-Control` sur les photos. |
| **argon2** | Hash des mots de passe (argon2id). Compilé en mode optimisé même en dev (`[profile.dev.package.argon2]`) : sinon une connexion prendrait plusieurs secondes. |
| **jsonwebtoken** | Tokens JWT (HS256) de l'authentification. Backend crypto `rust_crypto`.                                                                                                           |
| **image** | Décodage des photos uploadées (JPEG, PNG, WebP uniquement), orientation EXIF. |
| **fast_image_resize** | Redimensionnement en SIMD (AVX2/SSE4/NEON), plusieurs fois plus rapide que celui de `image`. |
| **webp** | Encodage WebP **avec perte** via **libwebp** (la bibliothèque de référence de Google, compilée depuis le C par `cc`). Aucun encodeur Rust pur ne fait du WebP avec perte de qualité équivalente. |
| **fastrand** | Suffixe aléatoire des noms de fichiers (pas besoin d'aléatoire cryptographique). |

Ces quatre crates sont utilisées uniquement par la crate interne `media`
(`crates/media`, voir [Photos](#photos)). Elle est compilée en mode
optimisé même en dev, avec ses dépendances (`[profile.dev.package.*]`),
comme argon2 : sinon un upload prendrait plusieurs secondes. Optimiser les
seules dépendances ne suffit pas : le code générique de `fast_image_resize`
est compilé dans la crate qui l'appelle, d'où une crate à part.

Le build de production (`cargo build --release`) est réglé pour la vitesse
d'exécution : `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`.

### Organisation du code

```
api/application/
├── Cargo.toml            # Workspace : l'API + les crates internes de crates/
├── build.rs              # Recompile quand une migration est ajoutée
├── migrations/           # Migrations SQL versionnées (<timestamp>_<nom>.sql)
├── crates/
│   └── media/            # Traitement et stockage des photos, SANS AUCUN code métier (voir Photos)
└── src/
    ├── main.rs           # Lanceur : appelle `api::app::run()`
    ├── lib.rs            # La lib `api` : tous les modules (réutilisés par les binaires : fixtures, imports…)
    ├── app.rs            # Démarrage : logs, pool, migrations, CORS, routeur, serveur
    ├── state.rs          # AppState : état partagé (pool PgPool, clés JWT, Media)
    ├── config.rs         # Configuration fixe et versionnée (≈ config/*.yaml de Symfony) : MEDIA_DIR…
    ├── error.rs          # AppError → réponse HTTP JSON (401, 403, 404, 409, 422…), `?` utilisable partout
    ├── pagination.rs     # Pagination par curseur (site) et par numéro de page (admin)
    ├── validation.rs     # Validation des formulaires (≈ contraintes Symfony), slugify
    ├── http.rs           # Réponses communes (Created)
    ├── show_content.rs   # ShowContent : champs communs produit/catégorie (≈ trait Symfony)
    ├── shipping.rs       # Modes de livraison : grilles de prix en dur
    ├── bin/
    │   └── fixtures.rs   # Fixtures : catalogue + admin (`cargo run --bin fixtures`)
    ├── auth/             # Connexion, JWT, hash des mots de passe, extracteur AdminUser
    ├── users/            # Un dossier par domaine métier
    │   ├── mod.rs        # Le routeur du domaine
    │   ├── model.rs      # Structs exposées par l'API (≈ entités)
    │   ├── repository.rs # TOUTES les requêtes SQL du domaine
    │   └── handlers.rs   # Handlers HTTP : extraient les paramètres, appellent le repository
    ├── categories/       # Arbre des catégories, category_show (+ admin_handlers.rs)
    ├── products/         # Produits d'une catégorie, product_show (+ admin_handlers.rs)
    ├── pictures/         # Photos : tailles et filtres du site (presets.rs), SQL, routes d'upload de l'admin
    └── purchases/        # Commandes (modèle + repository, pas encore de routes)
```

- **Le code est dans une lib** (`src/lib.rs`), `main.rs` ne fait que la
  lancer : les autres binaires (`src/bin/`, fixtures et futurs imports)
  utilisent exactement le même code que le serveur.

- **Un module par domaine métier**, chacun avec le même découpage. Chaque
  domaine expose son `router()`, fusionné dans `main.rs`.
- **Équivalences Symfony** : entité → struct de `model.rs` ; repository →
  fonctions de `repository.rs` ; contrôleur → `handlers.rs` ; routes →
  `mod.rs` ; DataFixtures → `src/bin/fixtures.rs` ; migrations Doctrine →
  `migrations/*.sql`.
- **Le SQL est confiné dans `repository.rs`**. Les handlers ne contiennent
  aucun SQL : ils traduisent HTTP ↔ appels au repository.
- **Les routes d'administration** d'un domaine sont dans son
  `admin_handlers.rs`, sous le préfixe `/admin/…`, et chaque handler prend
  `AdminUser` en paramètre (≈ `#[IsGranted('ROLE_ADMIN')]`).
- **SQL statique uniquement** : sqlx 0.9 refuse les chaînes SQL construites à
  l'exécution (protection contre l'injection). Les variantes d'une requête
  sont assemblées à la compilation avec `concat!` et des macros, et les
  `UPDATE` partiels avec `QueryBuilder` (valeurs toujours passées en
  paramètres).
- **Les erreurs passent par `AppError`**. `NotFound` donne une 404, une erreur
  sqlx donne une 500, avec un message générique renvoyé au client et le détail
  dans les logs serveur.
- **Le JSON est en camelCase** (`firstName`, `createdAt`…), la convention côté
  JS/Next.js.
- **Les migrations sont appliquées au démarrage de l'API** (`sqlx::migrate!()`).
  Elles sont embarquées dans le binaire, et sqlx garde la trace de celles déjà
  passées dans la table `_sqlx_migrations`.
- Les requêtes utilisent pour l'instant `query_as::<_, T>` (mapping via
  `FromRow`). La vérification à la compilation (`query_as!`) viendra avec
  **sqlx-cli** et le mode hors ligne (`cargo sqlx prepare`).

### Routes

| Méthode | Route         | Réponse                                                                    |
| ------- | ------------- | -------------------------------------------------------------------------- |
| GET     | `/health`     | `ok` si l'API répond **et** que la base est joignable (sinon 503)           |
| POST    | `/auth/login` | `{ email, password }` → `{ token }` (JWT valable 8 h). 401 si les identifiants sont faux |
| GET     | `/categories` | **Toutes** les catégories à plat `{ id, parentId, slug, designation }[]`, triées par désignation (pour le menu, pas de pagination : quelques centaines au plus) |
| GET     | `/categories/{slug}` | Une `Category` (ShowContent + `parent` + `children` directs avec leur `smallPicture` + `smallPicture` + `largePicture`), 404 si inconnue |
| GET     | `/categories/{slug}/products` | `{ items: ProductCard[], nextCursor }`, paginé comme `/users`. Chaque card a sa `picture` (position 1, ou `null`). Liste vide si le slug est inconnu |
| GET     | `/products/{slug}` | Un `Product` (ShowContent + `price` + `categories` directes + `pictures` triées par position), 404 s'il n'existe pas |
| GET     | `/media/files/{file}` | Un fichier (photo…), tel qu'enregistré (`file` vient du JSON) |
| GET     | `/media/cache/{filtre}/{file}` | La photo passée par un filtre (ex. `product_card` : 250 × 250), générée à la première demande si besoin |

Une photo est renvoyée sous la forme `{ file, alt }` : le front construit
l'URL (`/media/files/{file}` ou `/media/cache/{filtre}/{file}`).

Routes d'administration : toutes exigent `Authorization: Bearer <token>` d'un
utilisateur `ROLE_ADMIN` (401 sans token valide, 403 sans le rôle).

| Méthode | Route | Réponse |
| ------- | ----- | ------- |
| GET     | `/admin/users` | `{ items: User[], nextCursor }`, paginé par curseur (`?limit=`, `?after=`) |
| GET     | `/admin/users/{id}` | Un `User` (`id`, `email`, `roles`, dates) |
| GET     | `/admin/products` | `{ items, totalItems }`, `?page=`, `?itemsPerPage=` (20 par défaut, 100 max), `?search=` (contient, sur la désignation). Du plus récent au plus ancien. Prix brut (remise même expirée) |
| POST    | `/admin/products` | `{ designation }` → 201 `{ id }`. Slug déduit de la désignation (suffixé s'il est pris), prix 0 |
| GET     | `/admin/products/{id}` | ShowContent + `price` + `categoryIds` (catégories directes) + `pictures` (`{ id, name, alt, file, size, position }[]`) |
| PATCH   | `/admin/products/{id}` | N'importe quel sous-ensemble de `slug`, `designation`, `shortDescription`, `longDescription`, `metaTitle`, `metaDescription`, `priceStandard`, `priceDiscount` (`null` = pas de remise), `priceDiscountExpiresAt` (`null` = sans fin), `categoryIds`. Renvoie le produit à jour |
| DELETE  | `/admin/products/{id}` | 204. Ses photos sont supprimées (base et fichiers) |
| POST    | `/admin/products/{id}/pictures` | `multipart/form-data` : un ou plusieurs champs `files` (+ `alt` facultatif). Ajoutées à la suite (positions max + 1…), dans l'ordre d'envoi. Renvoie le produit à jour. 422 si un fichier n'est pas une image JPEG, PNG ou WebP valide |
| PUT     | `/admin/products/{id}/pictures/order` | `{ pictureIds }` : toutes les photos du produit, dans le nouvel ordre (positions 1, 2…). Renvoie le produit à jour |
| GET     | `/admin/categories` | `{ items, totalItems }`, mêmes paramètres, tri par désignation |
| POST    | `/admin/categories` | `{ designation, parentId? }` → 201 `{ id }` |
| GET     | `/admin/categories/{id}` | ShowContent + `parentId` + `smallPicture` + `largePicture` |
| PATCH   | `/admin/categories/{id}` | Sous-ensemble de `slug`, `designation`, descriptions, meta, `parentId` (`null` = racine). 422 si le parent est la catégorie elle-même ou une de ses descendantes |
| DELETE  | `/admin/categories/{id}` | 204 ; **409** si elle a des sous-catégories. Ses photos sont supprimées |
| PUT     | `/admin/categories/{id}/pictures/{small\|large}` | `multipart/form-data` : un champ `file` (+ `alt` facultatif). Remplace la photo (l'ancienne est supprimée). Renvoie la catégorie à jour |
| DELETE  | `/admin/pictures/{id}` | 204. Supprime la photo (base, fichier, vignettes). Pour un produit, les positions suivantes sont décalées |

Erreurs de validation : **422** `{ error, violations: [{ field, message }] }`,
avec `field` en camelCase comme dans le JSON envoyé (slug déjà pris, champ
obligatoire vide, slug mal formé, prix négatif…). Le front affiche chaque
message sous son champ. Pour l'arbre complet des catégories (listes de
choix de l'admin), l'admin réutilise la route publique `GET /categories`.

Chaque route fait **une seule requête SQL**. Les relations (parent, enfants,
catégories d'un produit) sont agrégées par Postgres avec `json_agg` dans la
même requête. Mesuré avec 200 000 produits (build debug) : 2 à 9 ms par appel,
moins d'1 ms d'exécution dans Postgres pour la liste d'une catégorie.

Le prix renvoyé tient compte de l'expiration : `discount` et
`discountExpiresAt` valent `null` si la remise a expiré (calcul fait en SQL).

### Conventions base de données

- **Clés primaires en UUID v7** (`DEFAULT uuidv7()`, natif depuis Postgres 18).
  Un UUID n'est pas devinable, contrairement à un entier auto-incrémenté : on
  peut l'exposer dans les URLs sans permettre l'énumération (`/users/1`,
  `/users/2`…). Comme la version 7 est **ordonnée dans le temps**, les
  insertions restent efficaces dans l'index, et la pagination par curseur
  fonctionne directement sur l'id.
- **`TIMESTAMPTZ`** pour toutes les dates : stockées en UTC.
- **`created_at` / `updated_at`** sur chaque table.
- **Email unique sans tenir compte de la casse** : index unique sur
  `lower(email)`. Les recherches doivent filtrer avec
  `WHERE lower(email) = lower($1)` pour utiliser cet index.
- **Mots de passe** : uniquement un hash (argon2id), dans `password_hash`.
  Cette colonne n'est lue que par le login, et n'est pas présente dans la
  struct `User`.
- **Recherche « contient »** (`ILIKE '%…%'`, admin) : index **trigrammes**
  (`pg_trgm`, GIN) sur `products.designation` et `categories.designation`.
  Un index B-tree classique ne sert pas pour un motif qui commence par `%`.

### Pourquoi sqlx plutôt qu'un ORM

- Écrire le SQL soi-même permet de **contrôler exactement** ce qui est chargé :
  les jointures, les colonnes, les agrégations. C'est souvent plus performant
  que le chargement automatique des relations d'un ORM.
- La vérification à la compilation détecte les erreurs de colonne ou de type
  avant l'exécution.
- sqlx n'est pas le plus rapide en benchmark brut (tokio-postgres et Diesel
  font un peu mieux), mais l'écart se mesure en microsecondes. Il est
  négligeable face au réseau et au temps d'exécution des requêtes dans
  Postgres.
- Pour les relations :
  - jointures SQL classiques ;
  - `json_agg` ou une seconde requête `WHERE id = ANY($1)` pour du un-à-plusieurs ;
  - `QueryBuilder` pour les filtres dynamiques du catalogue.

## Modèle de données

Le modèle est pensé « à la Symfony » puis traduit en Rust + SQL. Les montants
sont **en centimes** (entiers), les dates en `TIMESTAMPTZ`.

| Entité (Symfony) | Table(s) | Notes |
| --- | --- | --- |
| `User` | `users` | `email` (identifiant de connexion, unique sans tenir compte de la casse), `password_hash` (argon2id), `roles` (`TEXT[]`, à la Symfony : `ROLE_ADMIN`…). |
| `ShowContentTrait` | colonnes dans `categories` et `products` | `slug` (unique), `designation`, `short_description`, `long_description`, `meta_title`, `meta_description`, `created_at`, `updated_at`. En Rust : la struct `ShowContent`, embarquée avec `#[sqlx(flatten)]` + `#[serde(flatten)]` (Rust compose au lieu d'hériter). |
| `Category` | `categories` | `parent_id` (ManyToOne, NULL = racine) ; les `children` sont l'inverse via l'index sur `parent_id`. `small_picture_id` et `large_picture_id` (OneToOne vers `pictures`, `ON DELETE SET NULL`). |
| `Product` | `products` + `product_categories` | ManyToMany avec Category via `product_categories` (colonne `inherited`, voir plus bas). |
| `Picture` | `pictures` | `name` (nom du fichier d'origine), `alt`, `file` (chemin relatif du WebP enregistré), `size` (octets), `position` (ordre des photos d'un produit, de 1 à n sans trou : la 1 est celle de la card). `product_id` (ManyToOne inverse de `Product.pictures`, `ON DELETE CASCADE`), NULL pour une photo de catégorie. Index `(product_id, position)`. |
| `Price` (OneToOne) | colonnes `price_standard`, `price_discount`, `price_discount_expires_at` de `products` | **Intégré à la ligne du produit** (≈ Embeddable Doctrine) : aucune jointure pour afficher un prix. Exposé en objet `price` dans le JSON. `discountExpiresAt` est nullable (remise sans fin). |
| `Purchase` | `purchases` | Coordonnées du client, dates `paid_at`, `sent_at`, `delivered_at`, `cancelled_at`. |
| `Address` (OneToOne ×2) | colonnes `shipping_*` et `billing_*` de `purchases` | **Intégrée** à la commande. `postal_code` : 5 caractères (CHECK). |
| `ShippingMethod` (OneToOne) | colonnes `shipping_method_name`, `shipping_method_price` de `purchases` | **Intégré** à la commande : instantané du choix et du prix au checkout. |
| `PurchaseLine` | `purchase_lines` | OneToMany depuis Purchase. Copie de la désignation et du prix unitaire au moment de l'achat. |

Pourquoi intégrer les OneToOne dans la ligne parente : une commande ou un prix
sont lus en **une seule ligne**, sans jointure. Une table séparée ne se
justifierait que si l'objet vivait indépendamment (ex. : un carnet d'adresses
par client, plus tard).

Pour une **liste de produits** dans une catégorie, la table de liaison
`product_categories` a pour clé primaire `(category_id, product_id)`. La page
suivante s'obtient donc par un simple parcours d'index. Un second index
`(product_id, category_id)` sert le sens inverse.

`updated_at` n'est pas mis à jour par un trigger (coût à chaque écriture) :
les requêtes `UPDATE` devront le faire explicitement (`updated_at = now()`).

### Produits d'une catégorie parente

`/categories/{slug}/products` liste les produits liés à la catégorie dans
`product_categories`. Pour qu'un produit apparaisse aussi dans les catégories
parentes, il est lié **aussi à tous leurs ancêtres**, à l'écriture. La lecture
reste ainsi un simple parcours d'index, sans requête récursive.

- `inherited = false` : catégorie **choisie** dans l'admin (lien direct).
  C'est la seule que l'admin affiche et modifie, et la seule affichée sur la
  page produit.
- `inherited = true` : ancêtre ajouté **automatiquement** par l'API.
- L'API recalcule les liens hérités (`products::repository::rebuild_inherited_links`,
  2 requêtes en SQL récursif, quel que soit le nombre de produits) à chaque
  changement : catégories d'un produit, **déplacement** d'une catégorie (pour
  tous les produits de sa branche), suppression d'une catégorie.

## Photos

Équivalent de **VichUploaderBundle** (upload, nommage, rangement) et de
**LiipImagineBundle** (filtres), écrit à la main. Deux parties :

- **`crates/media`** : une crate à part, **sans aucun code métier** (ni SQL,
  ni produit, ni catégorie : le compilateur le garantit). Un fichier par
  responsabilité :

  | Fichier | Rôle |
  | --- | --- |
  | `decode.rs` | Octets → image : JPEG, PNG, WebP uniquement, orientation EXIF, limites |
  | `resize.rs` | Redimensionnement « cover » à un format exact (fast_image_resize) |
  | `encode.rs` | Image → WebP de N octets au plus (libwebp, recherche de la qualité) |
  | `naming.rs` | Nom unique : nom d'origine + suffixe aléatoire |
  | `sharding.rs` | Rangement sur 3 niveaux de 99 entrées (`dir_1/dir_1/dir_1/`…), compteur sous verrou de fichier |
  | `storage.rs` | Chemins sur le disque, écriture (atomique pour les filtres), suppression. Range des octets : servira aussi aux futurs types de fichiers |
  | `filter.rs` | Filtres nommés (≈ `filter_sets` de Liip) |
  | `pipeline.rs` | Enchaînement décodage → redimensionnement → encodage (+ filtres) |
  | `service.rs` | `Media` : la façade (`store`, `remove`, `filtered`), pool CPU borné |
  | `multipart.rs` | Lecture d'un formulaire `multipart/form-data` |
  | `serve.rs` | `GET /media/*` : fichiers + filtres générés à la demande |

- **`src/pictures/`** : le métier. Les formats et filtres du site
  (`presets.rs`), le SQL et les routes de l'admin.

### Traitement (à l'upload)

1. **Formats acceptés : JPEG, PNG et WebP**, reconnus à leur contenu (octets
   magiques), pas à l'extension ni au `Content-Type` envoyé. Tout le reste →
   422. Dimensions limitées (12 000 px) pour refuser les « bombes »
   (image minuscule en octets, énorme une fois décodée).
2. **Orientation EXIF** appliquée (photos de téléphone prises en portrait).
3. **Redimensionnement « cover »** : l'image remplit exactement le format
   cible, l'excédent est rogné au centre (ni déformation ni bandes) :

   | Photo | Format |
   | --- | --- |
   | Produit | 1200 × 1200 (carré) |
   | Catégorie, grande (`largePicture`, haut de la page catégorie) | 1200 × 675 (16:9) |
   | Catégorie, petite (`smallPicture`, card de la catégorie) | 250 × 250 |

4. **Conversion en WebP, toujours ≤ 100 Ko** : encodage avec perte en
   qualité 80, et si le fichier dépasse 100 Ko, recherche dichotomique de la
   meilleure qualité qui tient sous la limite (6 encodages au plus).
5. **Vignettes préparées tout de suite** (voir Filtres) : le premier visiteur
   ne les attend jamais.

Mesuré (build release, une photo de 12 Mpx en JPEG) : décodage 41 ms,
redimensionnement 19 ms, encodage 69 ms. Pire cas (bruit pur, qui oblige à
baisser la qualité en plusieurs passes) : 0,9 s, sous 100 Ko. En dev, un PNG
de 12 Mo et un WebP envoyés ensemble : 0,25 s pour toute la requête.

Le travail (CPU) tourne dans `spawn_blocking`, hors des threads qui
répondent aux requêtes, et un sémaphore limite les traitements simultanés au
nombre de cœurs : un gros upload ne ralentit pas le site. Les photos d'un
même envoi sont traitées en parallèle.

Les photos sont envoyées en `multipart/form-data` (binaire), pas en base64 dans
du JSON : 33 % d'octets en moins et aucun décodage base64.

### Nommage et rangement

- **Nom unique** : nom du fichier d'origine passé par `slugify`, suivi de 8
  caractères aléatoires (`IMG_2034.JPG` → `img-2034-k3x9a2bq.webp`). Le
  fichier est créé en exclusif (`O_EXCL`) : en cas de collision, on retire
  un autre suffixe. Un nom n'est jamais réutilisé.
- **Rangement sur 3 niveaux de dossiers, 99 entrées au plus par dossier**,
  pour **tous** les fichiers (photos de produits, de catégories, et plus tard
  d'autres types), sans aucun lien avec les données métier :

  ```
  media/files/dir_1/dir_1/dir_1/   ← 99 fichiers
  media/files/dir_1/dir_1/dir_2/   ← puis les 99 suivants… jusqu'à dir_1/dir_1/dir_99
  media/files/dir_1/dir_2/dir_1/   ← dir_1/dir_1 contient 99 dossiers : on passe à dir_1/dir_2
  media/files/dir_1/dir_99/dir_99/
  media/files/dir_2/dir_1/dir_1/   ← dossiers racines sans limite
  ```

  99³ = **970 299 fichiers par dossier racine** (96 millions pour 99
  racines). Aucun gros dossier : `ls`, sauvegardes, `rsync`… restent
  rapides. À l'affichage, la profondeur ne coûte rien : quelques recherches
  de nom dans le cache de répertoires du noyau, en mémoire.
- **Un compteur global**, `media/files/.sequence`, donne le rang `n` du
  prochain fichier ; son dossier se **calcule** (`dir_{n/99³+1}/
  dir_{(n/99²)%99+1}/dir_{(n/99)%99+1}`) : aucun dossier n'est jamais
  listé. Si le compteur est perdu, il est reconstitué une fois à partir des
  derniers dossiers existants.
- **Sûr en parallèle, y compris entre processus** (API + import automatisé
  lancés en même temps) : lecture et écriture du compteur et création du
  fichier se font sous un **verrou de fichier** (`flock`) sur `.sequence`.
  Le verrou ne dure que quelques appels système. Testé : 130 envois
  simultanés sur les 261 fichiers des fixtures → `dir_1/dir_1/dir_3`
  complété à 99, puis 94 dans `dir_1/dir_1/dir_4`, aucun dossier au-delà
  de 99.
- **Positions sans trou ni doublon**, même avec des ajouts et suppressions
  simultanés sur un même produit : chaque modification des photos d'un
  produit verrouille d'abord la ligne du produit (`UPDATE products`), puis
  relit les positions dans une **requête séparée** (en READ COMMITTED, elle
  voit alors ce que la transaction attendue vient de valider).
- Le chemin est fixé à l'upload et enregistré dans `pictures.file` (comme
  Vich). Il ne dépend d'aucune donnée métier : un fichier n'est **jamais
  déplacé**, son URL reste valable (et en cache navigateur) pour toujours.
- Supprimer une photo (ou son produit, ou sa catégorie) supprime le fichier et
  ses vignettes. Le compteur ne fait qu'avancer : une place libérée n'est
  pas réutilisée (sans incidence vu la capacité).

### Filtres (≈ LiipImagine)

Un filtre = un nom + un format, déclarés dans `src/pictures/presets.rs` :

| Filtre | Format | Usage |
| --- | --- | --- |
| `product_card` | 250 × 250 | Photo d'un produit sur sa card (listes de produits), vignettes de l'admin |

- URL : `/media/cache/{filtre}/{file}` → fichier
  `media/cache/{filtre}/{file}` : une **arborescence à part**, calquée sur
  celle des originaux (`media/files/{file}`), sans compteur (le chemin se
  déduit de l'original). Les vignettes ne comptent donc pas dans les 99
  entrées par dossier, et `media/cache/` peut être supprimé entièrement (il
  se régénère) ou exclu des sauvegardes.
- **Généré à l'upload** pour les photos de produits (depuis l'image déjà
  redimensionnée en mémoire, avant compression : meilleure qualité).
- **Sinon, généré à la première demande**, puis servi en statique (comme
  Liip) : utile après l'ajout d'un nouveau filtre ou si le cache est vidé.
  Écriture atomique (fichier temporaire + `rename`) : deux demandes
  simultanées ne produisent jamais de fichier tronqué.
- Ajouter un filtre : une ligne dans `presets.rs`, rien d'autre.

### Service des fichiers

- `GET /media/*` : `ServeDir` (tower-http), lecture asynchrone, `ETag` /
  `Last-Modified`, réponses `304`. Uniquement les `.webp` (ni le compteur
  `.sequence`, ni les fichiers temporaires ; à élargir à une liste
  d'extensions avec les futurs types de fichiers) ; chemins vérifiés (pas
  de `..`, de fichier caché, d'encodage `%`).
- **`Cache-Control: public, max-age=31536000, immutable`** : un fichier n'est
  jamais modifié (une nouvelle photo = un nouveau nom), le navigateur ne
  redemande jamais une photo déjà chargée.
- En production, mettre nginx (ou un CDN) devant : il sert `media/`
  directement et ne passe la main à l'API que pour une vignette pas encore
  générée :

  ```nginx
  location /media/ {
      root /chemin/vers/le/projet;      # contient media/ (le même dossier que celui monté dans l'api)
      try_files $uri @api;              # vignette absente → l'API la génère
      expires max;
  }
  ```

### Import automatisé

Le pipeline ne dépend pas de HTTP : `Media::store` prend une `Upload`
(octets ou image déjà décodée, nom d'origine, format, filtres à
préparer) et renvoie le chemin et la taille du fichier. Il reste à insérer
la ligne `pictures` (voir `src/pictures/repository.rs`). Les fixtures l'utilisent déjà pour générer
leurs photos (`src/bin/fixtures.rs`) ; un futur import (CSV, flux
fournisseur…) fera de même, en parallèle de l'API sans risque grâce au
verrou de fichier.

## Authentification

- **Connexion** : `POST /auth/login { email, password }` → `{ token }`. Email
  insensible à la casse.
- **Mot de passe** : argon2id, calculé dans `spawn_blocking` (un thread à
  part) pour ne jamais bloquer les autres requêtes pendant les ~30 ms de
  calcul. Si l'email est inconnu, on calcule quand même un hash factice : la
  réponse prend le même temps et ne révèle pas quels emails ont un compte.
- **Token** : JWT HS256 signé avec `JWT_SECRET`, valable **8 h**, contenant
  `sub` (id), `email`, `roles`, `exp`. **Sans état côté serveur** : vérifier
  un token est un simple calcul HMAC en mémoire, **aucune requête SQL** par
  appel authentifié. Pas de refresh token pour l'instant : au bout de 8 h,
  l'admin se reconnecte.
- **Protection des routes** : l'extracteur `AdminUser` en paramètre d'un
  handler (≈ `#[IsGranted('ROLE_ADMIN')]`). Il lit `Authorization: Bearer`,
  vérifie la signature et l'expiration, puis le rôle `ROLE_ADMIN` : 401 sans
  token valide, 403 sans le rôle.
- Les routes `users` (données personnelles) sont toutes réservées à l'admin.
- À prévoir avant la mise en production : limiter le nombre de tentatives de
  connexion (anti brute force).

### Modes de livraison

- **Configuration en dur** dans `src/shipping.rs` : une grille de prix par
  méthode, par tranche de poids (ex. `home` : jusqu'à 1 kg → x €, jusqu'à 2 kg
  → y €…). Les prix actuels sont **des exemples à remplacer**.
- Au checkout, le client choisit parmi les méthodes disponibles (au début
  uniquement `home`, donc pas de choix). Le prix est lu dans la grille d'après
  le poids de la commande et la méthode choisie, puis **copié** dans la
  commande (`shipping_method_name`, `shipping_method_price`).
- ⚠️ **À trancher** : le modèle `Product` n'a pas encore de **poids**. Il en
  faudra un (en grammes) pour calculer le poids de la commande.

### Commandes

Le module `purchases` contient le modèle et `repository::create` : une
transaction, et **toujours 2 requêtes**, quel que soit le nombre de lignes
(insertion des lignes en une fois avec `UNNEST`). Pas encore de routes : elles
viendront avec le checkout.

## Fixtures

Équivalent des DataFixtures Symfony : `src/bin/fixtures.rs`.

```bash
icargo run --bin fixtures                       # 31 catégories, 500 produits
icargo run --bin fixtures -- --products 200000  # gros volume, pour tester les perfs
icargo run --bin fixtures -- --product-pictures 500  # photos pour les 500 premiers produits (100 par défaut)
```

- ⚠️ **Vide les tables du catalogue** (`categories`, `products`,
  `product_categories`, `pictures`) **et le dossier des photos**
  (`/app/media`) avant de les remplir. Les commandes ne sont pas touchées.
- **Photos générées** (dégradés de couleur) et passées par le même pipeline
  que les uploads : petite et grande photo pour chaque catégorie, 1 à 3
  photos pour les 100 premiers produits (`--product-pictures 500` pour en
  mettre à plus de produits). Les autres produits restent sans photo, pour
  tester l'affichage par défaut. 261 photos traitées en ~3 s (en parallèle
  sur tous les cœurs).
- Crée l'utilisateur **admin** `contact@kdo-shop.fr` / `password`
  (`ROLE_ADMIN`). S'il existe déjà, son mot de passe et ses rôles sont remis
  à ces valeurs. Les autres users ne sont pas touchés.
- Arbre de catégories **sur 4 niveaux** (ex. Maison > Décoration > Bougies >
  Bougies parfumées), pour tester l'affichage des sous-catégories,
  sous-sous-catégories, etc. « Gastronomie » est une racine sans enfant.
- Produits répartis dans les catégories feuilles (liens directs), liés aussi
  à leurs ancêtres (liens hérités).
  1 produit sur 10 est dans une seconde catégorie (ManyToMany). 1 sur 4 a une
  remise (sans fin, en cours ou **expirée**, pour tester l'affichage).
- Génération déterministe (mêmes données à chaque lancement), insertions en
  masse avec `UNNEST` par paquets de 10 000, dans une seule transaction, puis
  `ANALYZE`. 200 000 produits en ~15 s.

## Front (Next.js)

### Principes de performance

- **Server Components par défaut.** Les pages sont rendues côté serveur et
  envoyées en HTML. Seuls les composants interactifs (menus, « Voir plus »)
  sont des composants client (`"use client"`).
- **Toutes les lectures du catalogue passent par des fonctions `'use cache'`**
  (`src/lib/catalog.ts`). L'API est appelée une fois par période de cache,
  quel que soit le nombre de visiteurs. Les pages sont du **HTML statique**,
  rafraîchi en arrière-plan (stale-while-revalidate) : `cacheLife('hours')`
  pour les catégories, `'minutes'` pour ce qui contient des prix. Les tags
  `categories` et `products` permettent à l'admin d'invalider le cache à la
  demande (voir [Admin](#admin-kfp-admin)).
- **Cache Components + Partial Prefetching** (`next.config.ts`).
  - Toutes les catégories sont **prérendues au build** (`generateStaticParams`).
  - Les produits ne le sont pas (il peut y en avoir des centaines de
    milliers) : un produit est rendu à sa première visite ou à son
    préchargement, puis servi en statique.
  - `params` est toujours lu **à l'intérieur d'un `<Suspense>`** : Next peut
    servir instantanément la coquille de la page pour un slug pas encore en
    cache.
- **`<Link prefetch={true}>`** sur les cards produit et les liens du menu :
  la page cible est préchargée quand le lien apparaît à l'écran, la navigation
  est instantanée.
- **Pas de police web** (police système) : rien à télécharger, pas de
  décalage de mise en page.
- Mesuré en production (`next build` + `next start`) : pages en cache servies
  en **6 à 9 ms**.
- Un slug inconnu affiche la page « introuvable » avec `noindex`, mais un
  statut HTTP 200 : le statut est déjà envoyé quand le contenu arrive en
  streaming. C'est le prix de la coquille instantanée.

### Photos

- **`<img>` simple, pas `next/image`** : les photos sont déjà à la bonne
  taille, en WebP et sous 100 Ko. L'optimiseur de Next referait ce travail
  à chaque nouvelle photo, sur le serveur Next, pour rien.
- URLs construites par `src/lib/media.ts` (`pictureUrl(file, filtre?)`), à
  partir de `NEXT_PUBLIC_API_URL` : le navigateur charge les photos
  **directement depuis l'API** (ou nginx/CDN en production).
- **Card produit** : filtre `product_card` (250 × 250, ~10 Ko) et non la photo
  de 1200 px. `loading="lazy"` sur les cards, `width`/`height` toujours
  renseignés (aucun décalage de mise en page).
- **Fiche produit** : photos dans l'ordre des positions, la première en
  `fetchPriority="high"` (c'est l'élément principal de la page).
- **Page catégorie** : grande photo en haut (`fetchPriority="high"`),
  sous-catégories en cards avec leur petite photo.
- Sans photo : un simple fond neutre, aucune image par défaut à télécharger.

### Appels à l'API

Deux wrappers de `fetch`, sur une base commune (`src/lib/api/core.ts`) :

| Wrapper | Fichier | Usage |
| --- | --- | --- |
| `apiServer` / `apiServerOrNull` | `src/lib/api/server.ts` (`server-only`) | Depuis le serveur, via `API_URL`. Toujours appelé dans une fonction `'use cache'`. `apiServerOrNull` renvoie `null` sur une 404 (→ `notFound()`). |
| `apiClient` | `src/lib/api/client.ts` | Depuis le navigateur, via `NEXT_PUBLIC_API_URL`, **directement vers l'API** (CORS), sans détour par le serveur Next. Utilisé dans les `queryFn` de TanStack Query, avec le `signal` d'annulation. |

- Les types des réponses sont dans `src/lib/api/types.ts`. Les réponses de
  notre propre API ne sont **pas** validées par zod à l'exécution : ce serait
  un coût de parsing à chaque réponse, sans bénéfice.
- **TanStack Query pour les appels depuis le navigateur uniquement** (ex. :
  « Voir plus »). Les données affichées au premier rendu viennent toujours du
  serveur (`'use cache'`), c'est plus rapide qu'un appel client après
  hydratation.
- **Le `QueryProvider` n'est pas dans le layout racine.** On l'ajoute autour des
  seuls composants qui en ont besoin, et le code de TanStack n'est chargé que
  sur ces pages. Le `QueryClient` est un singleton : son cache est partagé et
  survit aux navigations. Quand le panier arrivera (présent sur toutes les
  pages), on remontera le provider dans le layout.

### État partagé et formulaires (règles pour la suite)

- **État partagé** : atomes **jotai** (ou une solution équivalente qui ne
  re-rend que les composants abonnés, jamais toute l'app). Pas de Context
  React pour un état qui change souvent. L'état local reste dans le composant
  (`useState`), comme l'ouverture des menus. jotai sera installé au premier
  vrai besoin.
- **Formulaires** : **react-hook-form + zod** (validation du schéma, types
  déduits du schéma). Déjà utilisés dans l'admin ; à utiliser aussi pour les
  formulaires du site (checkout).

### Panier (prévu)

- Stocké **dans le `localStorage`**, uniquement les **ids et quantités**.
- Le front récupère les données complètes (désignation, prix…) **une fois par
  chargement de page**, en un seul appel à l'API pour tous les produits du
  panier.

### UI du site public : aucune librairie

(L'admin, lui, utilise shadcn : voir [Admin](#admin-kfp-admin).)

- **Aucune librairie de composants UI ni d'icônes sur le site public.** Les composants sont
  écrits à la main dans `src/ui/` (`Button`, `Drawer`, `Card`…), avec
  **uniquement les options dont on a besoin**.
- **Icônes** : des SVG faits main dans `src/ui/icons/`, tous basés sur le
  composant `Icon` (grille 24×24, trait 1.75, bouts arrondis, `currentColor`).
  Toute nouvelle icône doit passer par `Icon` pour rester cohérente.
- Le `Drawer` utilise l'élément natif `<dialog>`. Le navigateur gère seul le
  fond, le focus, la touche Échap et l'affichage au-dessus de tout. L'animation
  est en CSS (`transform` + `@starting-style`), sans JS.
- Style : **Tailwind CSS**, design volontairement minimal.

### Menu des catégories

L'arbre est construit **côté serveur**, dans la fonction en cache
`getCategoryTree`. Le client reçoit un arbre compact (`slug`, `designation`,
`children`) sans ids.

- **Desktop** (header) : les catégories racines. **Au survol** d'une racine
  qui a des enfants, une barre s'ouvre sous le header avec ses enfants. **Au
  clic** sur un enfant qui a lui-même des enfants, la barre affiche ses
  enfants à lui, et ainsi de suite (bouton « Retour », lien « Voir tout ‹
  catégorie › »). Une catégorie sans enfant est un lien direct. La barre se
  ferme quand la souris quitte le menu.
- **Mobile** (drawer) : un bouton burger ouvre le drawer avec les catégories
  racines. Le clic sur une catégorie qui a des enfants affiche ses enfants
  (même logique : « Retour », « Voir tout »). Un lien ferme le drawer.
- Le choix desktop/mobile se fait **en CSS** (`md:`), pas en JS : pas de
  décalage à l'hydratation. Les deux menus partagent `CategoryLevel`.

### Admin (`/kfp-admin`)

Reprend la structure et le comportement des admins de **cbdsiv** et
**notaire-martin** : sidebar sur desktop, drawer sur mobile, listes en cards
avec recherche, pagination numérotée et actions au survol (au toucher sur
mobile), création par une fenêtre (désignation seule) puis édition.

- **Connexion** sur `/login` : le token renvoyé par l'API est stocké dans le
  cookie `kdo_admin_token`, qui expire avec lui. Seuls les comptes
  `ROLE_ADMIN` peuvent entrer. Le navigateur envoie le token à l'API
  (`Authorization: Bearer`) via `adminRequest` (`lib/admin/api.ts`). Sur une
  401 (token expiré), il est renvoyé vers `/login`, qui le ramène ensuite à la
  page demandée.
- **`src/proxy.ts`** protège `/kfp-admin` : sans token admin valide,
  redirection vers `/login`. La signature du token est **vérifiée** côté
  serveur Next avec `JWT_SECRET` (HMAC en mémoire, `lib/admin/session.ts`),
  sans appel à l'API. Le proxy ne tourne **que** sur les URLs de l'admin
  (`matcher`) : aucun coût pour le site public. L'API revérifie le token à
  chaque appel de toute façon.
- **Édition champ par champ, à la sortie du champ** (comme cbdsiv) : pas de
  bouton « Enregistrer ». Chaque champ valide et modifié part en `PATCH` avec
  ce seul champ. Les erreurs de l'API (422) s'affichent sous le champ. Les
  selects et les cases à cocher (catégories d'un produit) s'enregistrent dès
  le clic.
- **Prix saisis en euros** (`12,90`), convertis en centimes pour l'API.
  Remise vide = pas de remise, date de fin vide = remise sans fin.
- **Catégories d'un produit** : l'arbre en cases à cocher. On coche la
  catégorie la plus précise, l'API ajoute les catégories parentes.
- **Photos** (champs repris de cbdsiv) : `PictureField` pour une photo seule
  (petite et grande photo d'une catégorie : clic pour remplacer, corbeille
  pour supprimer) et `MultiPictureField` pour les photos d'un produit (ajout
  de plusieurs fichiers d'un coup, clic sur une photo pour en faire la photo
  principale, flèches pour changer l'ordre, corbeille). Aperçu local pendant
  l'envoi. Le fichier d'origine est envoyé tel quel : tout le traitement est
  fait par l'API.
- **Mise à jour du site public** : après chaque modification réussie, l'admin
  appelle la server action `revalidateCatalog` (`lib/admin/revalidate.ts`),
  qui invalide les tags `products` et/ou `categories` du cache Next
  (`revalidateTag(tag, { expire: 0 })`). Le visiteur suivant d'une page
  concernée attend un rendu (quelques dizaines de ms) et voit la nouvelle
  version : un prix modifié n'est jamais servi périmé. La server action
  revérifie elle-même le token admin.
- **Requêtes** : hooks TanStack Query dans `lib/admin/requests/{queries,mutations}/`,
  un fichier par entité, clés centralisées dans `query-keys.ts`. Le `PATCH`
  renvoie l'objet à jour, mis directement dans le cache TanStack : pas de
  rechargement.
- **Listes** : pagination numérotée avec total (`COUNT(*)` + `OFFSET`). C'est
  plus lent que le curseur sur de gros volumes, mais ça ne concerne que
  l'admin : **le site public reste en pagination par curseur**. La page et le
  total sont lus en parallèle par l'API.

#### UI de l'admin : shadcn, isolé du site public

- **shadcn** (style `base-nova`, sur **Base UI** et non Radix : les
  composants prennent une prop `render` au lieu de `asChild`) et icônes
  **lucide**, comme notaire-martin. Les composants sont dans
  `src/components/admin/ui/`. On en ajoute avec `pnpm dlx shadcn@latest add <nom>` :
  `components.json` pointe vers les bons dossiers.
- **Aucun impact sur le site public** :
  - **JS** : Next découpe le code par route. Base UI, lucide,
    react-hook-form… ne sont chargés que sur `/kfp-admin` et `/login`.
    Vérifié sur le build : aucun code de l'admin dans le JS des pages
    publiques.
  - **CSS** : deux feuilles séparées. `app/globals.css` (site) ne scanne que
    le code public (`@source`, `@source not`). `components/admin/admin.css`
    (Tailwind + thème shadcn) n'est importé que par les layouts de l'admin.
    Mesuré : **12,6 Ko** de CSS sur le site, 82 Ko uniquement dans l'admin.
  - Les styles de base de l'admin sont limités par `html:has([data-admin])` :
    ils ne s'appliquent pas au site, même si la feuille reste chargée. Le
    retour au site se fait par un `<a>` (rechargement complet), pas par
    `next/link`.
  - **Garde-fou ESLint** (`no-restricted-imports`) : un fichier du site public
    ne peut pas importer `@/components/admin/*`, `@/lib/admin/*`, Base UI,
    lucide, shadcn, `clsx`, `tailwind-merge` ou `class-variance-authority`.

### Organisation du code

```
front/application/src/
├── proxy.ts                   # Protection de /kfp-admin (redirection vers /login)
├── app/                       # Routes (App Router)
│   ├── layout.tsx             # <html>/<body> uniquement + CSS du site
│   ├── not-found.tsx          # 404 des URLs inconnues (avec le cadre du site)
│   ├── (site)/                # Site public (groupe de routes : pas dans l'URL)
│   │   ├── layout.tsx         # Header + <main>
│   │   ├── not-found.tsx      # 404 des pages du site (notFound())
│   │   ├── page.tsx           # Accueil
│   │   ├── categorie/[slug]/page.tsx  # category_show
│   │   └── produit/[slug]/page.tsx    # product_show
│   ├── login/                 # Connexion (layout de l'admin + admin.css)
│   └── kfp-admin/             # Admin : layout (+ admin.css, QueryProvider), tableau de bord,
│       ├── produits/          #   produits (liste, [id] = édition)
│       └── categories/        #   catégories (liste, [id] = édition)
├── components/                # Composants métier du site
│   ├── Header.tsx             # Server Component : lit l'arbre en cache
│   ├── SiteShell.tsx          # Cadre des pages du site (header + main)
│   ├── menu/                  # DesktopMenu, MobileMenu, CategoryLevel (client)
│   ├── catalog/               # ProductCardItem, PictureImage, PriceTag, LoadMoreProducts
│   └── admin/                 # TOUT le front de l'admin
│       ├── admin.css          # Tailwind + thème shadcn, admin uniquement
│       ├── ui/                # Composants shadcn
│       ├── common/            # FormField(WithValidation), PictureField, MultiPictureField, ConfirmationDialog…
│       ├── layout/            # Sidebar, header mobile, drawer, menu utilisateur
│       ├── resource-list/     # Liste en cards : recherche, pagination, actions
│       ├── login/  dashboard/  products/  categories/
├── ui/                        # Composants UI du site, faits main
│   └── icons/                 # Icônes SVG faites main
└── lib/
    ├── api/                   # Wrappers fetch (server / client) + types de l'API
    ├── catalog.ts             # Lectures du catalogue en 'use cache' (tags products / categories)
    ├── query-client.tsx       # QueryProvider (TanStack, singleton)
    ├── routes.ts              # Construction des URLs
    ├── media.ts               # URLs des photos (pictureUrl(file, filtre?))
    ├── format.ts              # Formatage des prix
    └── admin/                 # Admin : token/cookie, session (serveur), adminRequest,
                               #   revalidation, requêtes TanStack, types, hooks, cn()
```

## Politique de tests

Ce qu'on teste, et à quel niveau. Les outils et les commandes sont décrits
dans [Tests](#tests).

| Partie | Unitaire | Intégration / composants | E2E |
| --- | --- | --- | --- |
| API | **Quasiment tout** : logique pure, validation, modèles, erreurs, crate `media` | **Les fonctionnalités importantes**, par HTTP sur une vraie base | — |
| Front (site public) | **Quasiment tous les fonctionnements** (fonctions, lectures du catalogue…) | **Quasiment tous les fonctionnements** des composants client | **Les parcours les plus importants** |
| Admin (front `/kfp-admin` et routes `/admin/*` de l'API) | **Pas de nouveaux tests** (voir ci-dessous) | **Pas de nouveaux tests** | — |

- **On teste des fonctionnements, pas un rendu figé** : aucun snapshot. Un
  test de composant vérifie ce que fait l'utilisateur (clic, saisie,
  navigation) et ce qu'il obtient, et éventuellement que les **éléments
  importants** sont présents (titre, prix, lien…). Pas la mise en page, les
  classes CSS ni l'ordre de détails visuels susceptibles de changer.
- **L'UX définitive n'est pas encore en place** : on ne teste que ce qui est
  stable. Exemple : sur la fiche produit, le `h1` oui ; l'affichage et
  l'ordre des photos, pas encore.
- **Admin (décision du 13/12/2026)** : on n'écrit plus de nouveaux tests
  pour l'admin, côté front comme côté API. Les tests existants sont gardés
  et maintenus (un test qui casse est corrigé, pas supprimé). **Seule
  exception, toujours testée : l'authentification et l'accès.** La
  connexion fonctionne, et ni les routes `/admin/*` de l'API ni l'interface
  `/kfp-admin` ne sont accessibles sans un token d'admin valide. Tests
  correspondants : `tests/api/auth.rs` (toutes les routes `/admin/*` : sans
  token, token invalide, d'un autre secret, expiré, sans le rôle),
  `src/proxy.test.ts`, `src/lib/admin/session.test.ts` et
  `src/components/admin/login/login.test.tsx`. Une nouvelle route `/admin/*`
  doit être ajoutée à la liste de `tests/api/auth.rs`.
- **Après chaque fonctionnalité** : écrire ses tests, mettre à jour ceux
  qu'elle modifie, puis rejouer toute la suite (`make test`). Voir aussi
  les règles permanentes de `CLAUDE.md`.

### Pas encore en place

- **Tests E2E** (Playwright) et **tests de charge** (k6) : l'outillage est
  prêt (un test de chaque), l'écriture des tests est reportée.
- **Admin** : pas de nouveaux tests, sauf authentification et accès (voir plus haut).

Parcours E2E prévus (liste non exhaustive), à écrire au fur et à mesure que
les fonctionnalités et l'UX définitive arrivent :

| Parcours | Statut de la fonctionnalité |
| --- | --- |
| Affichage des produits (listing d'une catégorie, fiche produit : `h1`, prix) | Existe |
| Navigation dans les catégories et vers les produits, **sur desktop et sur mobile** | Existe |
| Pagination (« Voir plus ») | Existe |
| Filtres | À venir |
| Tri | À venir |
| Panier (ajout, quantités, suppression, persistance) | À venir |
| Formulaire de checkout | À venir |
| Produits suggérés | À venir |

## Tests

### Stack

| Suite | Outil | Ce qui est testé |
| --- | --- | --- |
| API, unitaire | `cargo test --lib` | Logique pure, dans le fichier testé (`#[cfg(test)] mod tests`). Aucune base |
| API, intégration et fonctionnel | `#[sqlx::test]` + tower `oneshot` | L'API complète (`api::app::router`) appelée **en mémoire** (aucun serveur HTTP), sur une **vraie base PostgreSQL** créée pour chaque test |
| Front, unitaire | Vitest (projet `unit`, environnement Node) | Fonctions pures (`*.test.ts`) |
| Front, composants | Vitest (projet `components`, jsdom) + Testing Library | Composants client (`*.test.tsx`), par ce que voit et fait l'utilisateur |
| E2E | Playwright (Chromium) | Navigateur → Next (SSR) → API → PostgreSQL → fichiers |
| Charge | k6 | L'API en build release, avec des seuils qui échouent en cas de régression |

Les Server Components async de Next ne sont pas testables avec Vitest
(limite documentée par Next) : ils sont couverts par les tests E2E.

### Commandes

Tout passe par le `Makefile` (`make help`), et tout tourne dans Docker :
rien à installer sur la machine, mêmes commandes en local et en CI.

| Commande | Suite | Services démarrés | Durée mesurée¹ |
| --- | --- | --- | --- |
| `make test-api-unit` | API, unitaires (85 tests, dont 34 de la crate `media`) | aucun | 2,4 s |
| `make test-front-unit` | Front, unitaires (73 tests) | aucun | 2,3 s |
| `make test-unit` | Tous les unitaires (API et front en parallèle) | aucun | 3,8 s |
| `make test-api-integration` | API, intégration (53 tests) | base de test | 6,6 s (base démarrée) |
| `make test-front-components` | Front, composants (32 tests) | aucun | 4,5 s |
| `make test-front` | Front, unitaires et composants (un seul passage de Vitest) | aucun | 5,9 s |
| `make test-e2e` | E2E (1 test) | base, API, front | 28 s |
| `make test` | Toute la suite fonctionnelle, hors charge (unitaires, intégration et composants en parallèle, puis E2E) | base, API, front | ~41 s |
| `make test-all` | Absolument tout : suite fonctionnelle, puis charge | base, API, front, API release | ~80 s (+ ~1 min 15 si le code de l'API a changé : voir ci-dessous) |
| `make test-perf` | Charge (k6, 20 s de charge) | base, API release | 36 à 41 s (+ ~1 min 15 si le code de l'API a changé) |
| `make coverage-api` | Couverture API (unitaires + intégration) | base de test | 4 à 9 s (2 min 30 au premier lancement : compilation instrumentée) |
| `make coverage-front` | Couverture front (unitaires + composants) | aucun | 3,4 s |
| `make lint` | Qualité : Clippy (`-D warnings`) et ESLint, en parallèle (`lint-api`, `lint-front` séparément) | aucun | ~10 s |
| `make test-deps` | Installe les dépendances des tests (CI). `test-deps-front` / `test-deps-e2e` séparément | | |
| `make test-env-down` | Arrête l'environnement de test (tout est effacé) | | |

¹ Commande complète (démarrage des conteneurs compris), dépendances déjà
compilées et images déjà téléchargées, sur la machine de dev. Premier
lancement : compilation (API de test, `cargo-llvm-cov`, API en release) et
téléchargement des images Playwright (~1,5 Go) et k6 en plus. **Charge** :
l'API est recompilée en release (LTO complet, ~1 min 15) à chaque fois que
son code a changé depuis le dernier lancement.

Les suites sont indépendantes : `make test-unit` et `make test` lancent en
parallèle celles qui peuvent l'être (sorties regroupées par suite). Pour
itérer sur un test précis, la commande sous-jacente s'utilise directement,
par exemple :

```bash
docker compose -f compose.test.yaml run --rm -T api-test cargo test --test api pictures
docker compose -f compose.test.yaml run --rm --no-deps -T front-test pnpm vitest run multi-picture
ipnpm test:watch          # Vitest en mode watch, dans le conteneur de dev du front
```

### Environnement de test

`compose.test.yaml` est un **projet Docker séparé** (`kdo-shop-test`) :
réseau, base et fichiers à lui. Il ne touche jamais aux données de dev.

- **`database-test`** : PostgreSQL 18 **en mémoire** (tmpfs), `fsync`,
  `synchronous_commit` et `full_page_writes` désactivés. Beaucoup plus
  rapide, et sans importance pour des données jetables. Effacée à l'arrêt.
- **`api-test`** : l'API (build debug) sur cette base, pour les tests E2E.
  Ses fichiers (`/app/media`) sont en mémoire (tmpfs). Elle sert aussi de
  conteneur pour `cargo test` (`run --rm` : conteneur jetable).
- **`front-test`** : `next dev` relié à `api-test`. Son `.next` est en
  mémoire : aucun conflit avec le serveur de dev, aucun cache d'un
  lancement précédent.
- **`e2e`** : l'image officielle Playwright (navigateurs inclus). Elle
  partage le réseau de `front-test` : le navigateur ouvre
  `http://localhost:3000`, la seule origine qu'accepte `next dev` (pas de
  `allowedDevOrigins` à configurer). Ses dépendances (`npm ci`) sont
  installées par **`e2e-deps`**, même image sans le réseau de `front-test`
  (qui n'a pas besoin de tourner) : sinon `make test-deps` échoue sur un
  environnement neuf, comme en CI.
- **`api-perf`** : l'API en **release** (LTO) sur un catalogue de 20 000
  produits, pour k6 uniquement.
- **`k6`** : l'image officielle k6.

Variables : `.env.test`, versionné (aucune valeur secrète : base jetable,
secret JWT de test). `USER_UID`/`USER_GID` viennent du Makefile (`id -u`),
pour que les fichiers créés appartiennent à l'utilisateur courant.

**Aucune recompilation inutile** : les volumes de cache du dev (compilation
Rust, crates, store pnpm) sont partagés (`external`, créés par le Makefile
s'ils n'existent pas, en CI par exemple). Les images Docker sont les mêmes
que celles du dev.

### Isolation des données

- **API, intégration** : `#[sqlx::test]` crée une **base par test**
  (`_sqlx_test_…`, migrations appliquées) sur le serveur de test, puis la
  supprime. Les tests sont indépendants et tournent en parallèle. Chaque
  test a son propre dossier de fichiers (dossier temporaire supprimé à la
  fin), et son administrateur (créé, puis connecté par la vraie route
  `/auth/login`).
- **E2E** : avant chaque lancement, le catalogue et les fichiers d'`api-test`
  sont remis à l'état des fixtures (déterministes), et `front-test` est
  redémarré (cache Next vide). Les tests s'appuient sur ces données connues.
- **Charge** : `api-perf` régénère son catalogue à chaque lancement. Il
  utilise la même base que les E2E : ne pas lancer les deux en même temps
  (les E2E remettent de toute façon leurs données en place au lancement
  suivant).
- Aucun service externe pour l'instant. Les futurs (paiement, emails…)
  devront être simulés dans les tests.

### Couverture de code

| Commande | Outil | Rapports |
| --- | --- | --- |
| `make coverage-api` | `cargo-llvm-cov` (instrumentation LLVM, installé dans l'image) | `api/application/coverage/html/index.html`, `coverage/lcov.info`, résumé dans la console |
| `make coverage-front` | Vitest + `@vitest/coverage-v8` | `front/application/coverage/index.html`, `coverage/lcov.info`, résumé dans la console |

Le format LCOV est celui qu'attendent les outils de CI (Codecov, SonarQube,
commentaires de PR…). La couverture des tests E2E n'est pas mesurée. La
couverture sert à repérer le code non testé, pas à viser un pourcentage.

- Côté API, les outils de lancement (`src/bin/` : fixtures, `src/main.rs`)
  sont exclus du calcul. La compilation instrumentée est **incrémentale**
  (`--no-clean`, seules les mesures précédentes sont effacées) : 4 à 9 s au
  lieu de plusieurs minutes. Si un rapport semble incohérent après un gros
  changement (fichier supprimé…), repartir de zéro :
  `docker compose -f compose.test.yaml run --rm --no-deps -T api-test cargo llvm-cov clean --workspace`.
- Point de départ mesuré (avant la mise à niveau de la couverture) : API
  41,5 % des lignes, front 6,8 %. Voir [Politique de tests](#politique-de-tests)
  pour ce qui est couvert aujourd'hui.

### Écrire un test

- **Rust, unitaire** : `#[cfg(test)] mod tests` dans le fichier testé
  (exemples : `crates/media/src/sharding.rs`).
- **API, intégration** : un fichier par domaine dans
  `api/application/tests/api/` (ex. `pictures.rs`), déclaré dans
  `tests/api/main.rs`. Un seul binaire de test pour tous : compilé et lié
  une fois. Outils dans `tests/api/support/` : `TestApp::new(db)` (l'API
  complète), `admin()` / `visitor()` (clients HTTP connecté ou anonyme, avec
  `create_category`, `create_product_in`, `upload`…), `token_for(email,
  roles)`, `stored_files()` (fichiers sur le disque), `png` / `jpeg`.

  ```rust
  #[sqlx::test]
  async fn mon_test(db: PgPool) {
      let app = TestApp::new(db);
      let token = app.admin_token().await;
      let response = send_json(&app.router, Method::GET, "/admin/products", Some(&token), None).await;
      assert_eq!(response.status, StatusCode::OK);
  }
  ```

  Tester par HTTP ce qu'observe un client (statuts, JSON, fichiers servis),
  pas les détails internes : les tests survivent aux refactorisations.
- **Front** : `*.test.ts` (fonction pure) ou `*.test.tsx` (composant) à côté
  du fichier testé. Pour les composants, requêtes par rôle et nom
  accessible (`getByRole("button", { name: … })`) et `userEvent`. Du code
  non React qui a besoin du navigateur (cookies, `window.location`) reste en
  `*.test.ts`, avec `// @vitest-environment jsdom` en tête de fichier.
  Outils partagés dans `src/test/` (exclus de la couverture et du garde-fou
  ESLint) : `renderWithQuery` / `renderHookWithQuery` (QueryClient neuf par
  test), `mockApi` (fausse API à la place de `fetch`, qui garde la liste des
  requêtes reçues), `signToken` (JWT signé comme ceux de l'API).
  `vitest.setup.ts` complète jsdom (`<dialog>.showModal`, URLs d'objets).
- **E2E** : `e2e/tests/*.spec.ts`, sur les données des fixtures. Pas
  d'attente fixe (`waitForTimeout`) : les assertions de Playwright
  attendent d'elles-mêmes.
- **Charge** : `perf/*.js` (k6), avec des seuils (`thresholds`) : la
  commande échoue si l'un d'eux est dépassé.
- **Non-régression** : un test qui reproduit un bug doit échouer sans la
  correction. Le premier test d'intégration (`pictures.rs`) en est un : il
  reproduit le bug des positions en double, vérifié en réintroduisant
  l'ancien code (échec 3 fois sur 3).

### CI : qualité et tests (`.github/workflows/tests.yml`)

Lancé sur chaque pull request vers `main` (et à chaque push sur `main`).
**Doit passer pour pouvoir merger** : à activer dans GitHub, voir plus bas.
Deux jobs en parallèle, qui ne font qu'appeler le `Makefile` (mêmes
commandes qu'en local) :

| Job | Commandes | Ce qui est vérifié |
| --- | --- | --- |
| `quality` | `make test-deps-front`, puis deux étapes : `make lint-api` (Clippy) et `make lint-front` (ESLint, jouée même si Clippy échoue) | Clippy sur toute l'API, tests compris (`-D warnings` : un avertissement fait échouer) et ESLint |
| `tests` | `make test-deps`, `make test` | Unitaires, intégration, composants, puis E2E. En cas d'échec, le rapport Playwright est joint au run (artefact `e2e-report`, gardé 7 jours) |

- Un nouveau push sur la même branche annule la vérification en cours.
- **Tests de charge exclus** : sur un runner partagé, les durées varient
  trop pour des seuils fiables. Les lancer à la main (`make test-perf`)
  après une modification qui touche aux performances.
- **Aucun cache entre deux pipelines** (choix assumé : rien à maintenir).
  Chaque run reconstruit les images de test (dont `cargo-llvm-cov`) et
  recompile l'API : compter plusieurs minutes par job.
- `make test` télécharge les crates (`cargo fetch`) **avant** de lancer en
  parallèle les tests unitaires et d'intégration de l'API : les deux
  conteneurs partagent le cache des crates mais pas le verrou de cargo, et
  sur un cache vide (CI) ils décompressaient la même crate en même temps
  (`failed to unpack package … File exists`).
- **Rendre le passage obligatoire** (une fois, dans GitHub) : Settings →
  Branches (ou Rules → Rulesets) → règle sur `main` → *Require a pull
  request before merging* et *Require status checks to pass*, avec les
  checks `quality` et `tests`. Ils n'apparaissent dans la liste qu'après une
  première exécution du workflow.

## Déploiement (`.github/workflows/autodeploy.yml`)

Workflow **manuel uniquement** : onglet Actions → *Autodeploy* → *Run
workflow*. Repris de notaire-martin.

1. **`build_and_push_images`** : construit une image par application et les
   pousse sur `ghcr.io` avec les tags `latest` et la date (`20261213-1830`) ;
   seules les 5 dernières versions de chaque image sont gardées.
   - `ghcr.io/arotcarena/kdo-shop-api` (`api/Dockerfile.prod`) : compilation
     en release (LTO), puis une image Debian minimale avec le seul binaire
     (~90 Mo). Pas les fixtures (elles vident le catalogue).
   - `ghcr.io/arotcarena/kdo-shop-front` (`front/Dockerfile.prod`) :
     `next build`, puis une image avec le résultat et les seules
     dépendances de production (~700 Mo).
   - Les images de dev (`Dockerfile`) ne sont pas touchées.
2. **`deploy`** : en SSH sur le serveur, dans `SERVER_PROJECT_DIR` :
   `docker compose pull api front` ; démarrage de ce qui ne tourne pas (la
   base au premier déploiement) ; **recréation d'`api` et `front`**, en
   attendant qu'ils soient *healthy* (sinon le déploiement échoue) ; puis
   `up -d --remove-orphans` et `docker image prune`. **Pas de `down`** : la
   base n'est jamais arrêtée. **Les migrations sont appliquées par l'API à
   son démarrage** : aucune étape dédiée.

### Le build du front a besoin de l'API

`next build` prérend le menu et les pages catégorie en appelant l'API
(`API_URL`). Le workflow le fait **contre l'API de prod**
(`PUBLIC_API_URL`) : le site est prérendu avec les vraies données. Si elle
ne répond pas, le workflow **s'arrête avant de builder**, plutôt que de
déployer un site sans catalogue.

**Premier déploiement** : l'API de prod n'existe pas encore. Cocher
**`first_deploy`** au lancement : le front est alors buildé contre une API
temporaire, lancée dans le runner à partir de l'image qui vient d'être
construite, sur une base vide (comme la base de prod à ce moment-là). Les
catégories créées ensuite dans l'admin apparaissent sur le site par la
revalidation habituelle. Les déploiements suivants se font case décochée.

`NEXT_PUBLIC_API_URL` (inscrite dans le JS du navigateur) vaut aussi
`PUBLIC_API_URL`. Au runtime, le serveur Next utilise l'`API_URL` du `.env`
du serveur (réseau Docker interne).

### Configuration GitHub

Settings → Secrets and variables → Actions :

| Nom | Type | Valeur |
| --- | --- | --- |
| `SSH_PRIVATE_KEY` | Secret | Clé privée SSH (complète, lignes `BEGIN`/`END` comprises) dont la clé publique est dans `~/.ssh/authorized_keys` de `SERVER_USER` |
| `SERVER_HOST` | Secret | Adresse (IP ou nom) du serveur |
| `SERVER_USER` | Secret | Utilisateur SSH, membre du groupe `docker` |
| `SERVER_PROJECT_DIR` | Secret | Dossier du projet sur le serveur (contient `compose.yaml` et `.env`) |
| `PUBLIC_API_URL` | **Variable**, onglet *Variables* (pas *Secrets* : le workflow lit `vars.`, un secret n'y est pas visible) | URL publique de l'API : le domaine du site suivi de `/api`, sans `/` final (ex. `https://kdo-shop.fr/api`). Pas secrète : elle est dans le JS du site |

Le push sur `ghcr.io` utilise le `GITHUB_TOKEN` du workflow : rien à créer.

### Sur le serveur

Le serveur a un **Traefik principal**, partagé par tous les sites : il reçoit
le trafic HTTPS et le distribue selon les labels Docker des conteneurs (même
fonctionnement que notaire-martin). kdo-shop n'a **pas de proxy à lui**
(pas d'Apache ni de nginx) : les labels sont posés directement sur `api` et
`front`, Traefik route selon le chemin.

| URL | Service | Router Traefik |
| --- | --- | --- |
| `https://${DOMAIN}/api/…` | `api` (port 8080), préfixe `/api` retiré : `/api/categories` → `/categories` | `kdo-shop-api` (priorité haute) |
| `https://${DOMAIN}/…` (tout le reste) | `front` (port 3000) | `kdo-shop-front` |

- **Un intermédiaire de moins** à chaque requête (Traefik → application,
  au lieu de Traefik → proxy du site → application), une image de moins à
  construire et à faire tourner.
- **Un seul domaine** : le navigateur appelle l'API sur la même origine que
  le site, donc sans requête préalable CORS (`OPTIONS`) avant les appels de
  l'admin.
- **Photos** : `https://${DOMAIN}/api/media/…`, servies par l'API (Traefik
  ne sert pas de fichiers). Si un jour cela devient un goulot
  d'étranglement : un petit conteneur nginx dédié à `/api/media`, avec ses
  propres labels, sans rien changer d'autre.

Le `compose.yaml` et le `.env` du serveur ne sont **pas versionnés** : ils
sont créés à la main dans `SERVER_PROJECT_DIR`. Le workflow attend des
services nommés **`api`** et **`front`**.

```yaml
services:
  api:
    image: ghcr.io/arotcarena/kdo-shop-api:${DATE_TAG:-latest}
    restart: always
    env_file: .env
    depends_on:
      database:
        condition: service_healthy
    volumes:
      # Photos : hors des conteneurs, survivent aux déploiements (à sauvegarder, sauf cache/)
      - ./media:/app/media
    labels:
      - traefik.enable=true
      # Deux réseaux : Traefik doit passer par le sien
      - traefik.docker.network=proxy-net
      - traefik.http.routers.kdo-shop-api.rule=Host(`${DOMAIN}`) && PathPrefix(`/api`)
      # Explicite : passe toujours avant le router du front
      - traefik.http.routers.kdo-shop-api.priority=100
      - traefik.http.routers.kdo-shop-api.entrypoints=websecure
      - traefik.http.routers.kdo-shop-api.tls=true
      - traefik.http.routers.kdo-shop-api.tls.certresolver=le
      - traefik.http.routers.kdo-shop-api.middlewares=kdo-shop-api-strip
      - traefik.http.middlewares.kdo-shop-api-strip.stripprefix.prefixes=/api
      - traefik.http.services.kdo-shop-api.loadbalancer.server.port=8080
    networks:
      - proxy-net
      - default

  front:
    image: ghcr.io/arotcarena/kdo-shop-front:${DATE_TAG:-latest}
    restart: always
    env_file: .env
    depends_on:
      - api
    labels:
      - traefik.enable=true
      - traefik.docker.network=proxy-net
      - traefik.http.routers.kdo-shop-front.rule=Host(`${DOMAIN}`)
      - traefik.http.routers.kdo-shop-front.priority=1
      - traefik.http.routers.kdo-shop-front.entrypoints=websecure
      - traefik.http.routers.kdo-shop-front.tls=true
      - traefik.http.routers.kdo-shop-front.tls.certresolver=le
      - traefik.http.services.kdo-shop-front.loadbalancer.server.port=3000
    networks:
      - proxy-net
      - default

  # Uniquement sur le réseau interne : jamais exposée
  database:
    image: postgres:18
    restart: always
    environment:
      POSTGRES_USER: ${POSTGRES_USER}
      POSTGRES_PASSWORD: ${POSTGRES_PASSWORD}
      POSTGRES_DB: ${POSTGRES_DB}
    volumes:
      - database-data:/var/lib/postgresql
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U $${POSTGRES_USER} -d $${POSTGRES_DB}"]
      interval: 5s
      timeout: 5s
      retries: 10

volumes:
  database-data:

networks:
  proxy-net:
    external: true
  default:
```

`.env` du serveur (lu par Compose pour `${DOMAIN}`… et passé aux conteneurs
par `env_file`) :

```dotenv
DOMAIN=kdo-shop.fr

POSTGRES_USER=kdo
POSTGRES_PASSWORD=...            # openssl rand -hex 24 (aucun caractère spécial d'URL)
POSTGRES_DB=kdo
DATABASE_URL=postgres://${POSTGRES_USER}:${POSTGRES_PASSWORD}@database:5432/${POSTGRES_DB}

JWT_SECRET=...                   # openssl rand -hex 32 (jamais celui du dev)
CORS_ORIGINS=https://kdo-shop.fr
RUST_LOG=info

# Front : l'API vue du serveur Next (réseau interne) et du navigateur
API_URL=http://api:8080
NEXT_PUBLIC_API_URL=https://kdo-shop.fr/api   # = PUBLIC_API_URL de GitHub
```

- Le dossier `./media` doit être accessible en écriture à l'UID **1000**
  (utilisateur du conteneur de l'API) : `mkdir -p media && sudo chown -R 1000:1000 media`.
- **Revenir à une version précédente** : `DATE_TAG=20261213-1830 docker
  compose up -d api front` (tags visibles dans les paquets du dépôt GitHub,
  les 5 dernières versions sont gardées).
- Si les paquets `ghcr.io` sont privés, le serveur doit être connecté au
  registre une fois : `docker login ghcr.io` (utilisateur GitHub + token
  avec le droit `read:packages`).
- **À prévoir** : un moyen de créer le premier administrateur en prod (les
  fixtures, qui le font en dev, vident aussi le catalogue et ne sont pas
  dans l'image).

## Règles de performance

Ces règles comptent bien plus que le choix des bibliothèques :

1. **Index** sur toutes les colonnes filtrées, triées ou jointes. Vérifier les
   requêtes importantes avec `EXPLAIN ANALYZE`.
2. **Pagination par curseur** (`WHERE id > $1 LIMIT n`) plutôt que `OFFSET`,
   qui ralentit à mesure que l'on avance dans les pages. Elle est implémentée
   dans `pagination.rs`, avec une ligne de plus chargée pour savoir s'il existe
   une page suivante.
3. **Jamais de N+1** : aucune requête SQL dans une boucle.
4. **Ne sélectionner que les colonnes utiles** : pas de `SELECT *` sur les
   listes.
5. **Pool de connexions** partagé via le state d'axum, et correctement
   dimensionné.
6. **Cache** (en mémoire ou Redis) pour les données souvent lues et rarement
   modifiées : catalogue, catégories.
7. **Recherche** : le full-text search de Postgres au début. Un moteur dédié
   (Meilisearch…) seulement si le besoin s'en fait sentir.
8. **Une route = une requête SQL** autant que possible. Les relations sont
   agrégées en JSON par Postgres (`json_agg`), et les insertions multiples
   passent par `UNNEST`.
9. **Pas de jointure inutile** : les relations OneToOne qui ne vivent pas
   seules sont intégrées à la ligne parente.
10. **Photos** : WebP ≤ 100 Ko au format exact d'affichage, vignettes
    préparées à l'upload, cache navigateur d'un an (`immutable`), traitement
    CPU hors des threads de l'API.

Côté front :

11. **Server Components + `'use cache'`** pour tout ce qui s'affiche au premier
    rendu. Les appels client (TanStack Query) sont réservés aux interactions.
12. **Le moins de JS possible côté client** : `"use client"` uniquement sur les
    feuilles interactives. Les providers ne sont posés que là où on en a besoin.
    Aucune librairie UI ou d'icônes.
13. **Lire `params` dans un `<Suspense>`** et précharger les liens importants
    (`prefetch={true}`).
14. **État partagé sans re-rendu global** (jotai), jamais de Context pour un
    état qui change souvent.
15. **L'admin ne doit rien coûter au site public** : code et CSS de l'admin
    isolés (voir [Admin](#admin-kfp-admin)), garde-fou ESLint. Les
    compromis de confort (pagination numérotée avec total, shadcn) sont
    acceptés **uniquement** dans l'admin.

## Journal des décisions

- **Front en Next.js** : le front Vite de départ a été remplacé par Next.js
  (App Router). L'API reste pensée comme une API indépendante, consommable par
  n'importe quel client.
- **Port 3000** pour le front (défaut de Next.js).
- **pnpm** comme package manager pour le front.
- **Tailwind CSS v4** pour le style du front.
- **Port 8080** pour l'API.
- **PostgreSQL 18** comme base de données, dans le service `database`, avec ses
  identifiants dans `.env`.
- **sqlx** pour l'accès aux données.
- **Organisation de l'API par domaine métier** (`users/`…), avec le SQL confiné
  dans les repositories.
- **UUID v7** comme clés primaires, **JSON en camelCase**, **pagination par
  curseur** sur toutes les listes.
- **Migrations appliquées au démarrage** de l'API.
- **OneToOne intégrés à la ligne parente** (Price dans products ; Address et
  ShippingMethod dans purchases) : aucune jointure.
- **ShowContentTrait → struct `ShowContent`** composée avec `flatten`.
- **Produits liés à leur catégorie et à tous ses ancêtres** : liste d'une
  catégorie sans requête récursive.
- **Remise expirée filtrée en SQL** : le front affiche le prix reçu tel quel.
- **Fixtures** en binaire Rust (`cargo run --bin fixtures`), déterministes,
  insertions en masse.
- **Modes de livraison en dur** dans `src/shipping.rs`, prix copié dans la
  commande au checkout.
- **CORS** (tower-http) : le navigateur appelle l'API directement.
- **Front : Server Components + `'use cache'`**, catégories prérendues au
  build, produits rendus à la demande puis mis en cache.
- **Routes du front en français** : `/categorie/{slug}`, `/produit/{slug}`.
- **TanStack Query** uniquement pour les appels depuis le navigateur, provider
  local (pas dans le layout racine tant que ce n'est pas nécessaire).
- **Aucune librairie UI ni d'icônes** : `src/ui/` et `src/ui/icons/` faits main.
- **jotai** pour l'état partagé, **react-hook-form + zod** pour les
  formulaires (installés au premier besoin).
- **Panier dans le `localStorage`** (ids + quantités), données complètes
  chargées une fois par chargement de page.
- **Users** : `email` (identifiant unique), `password_hash` (argon2id),
  `roles` (`TEXT[]`). Prénom et nom retirés.
- **Authentification JWT** (HS256, 8 h, sans refresh token), sans état côté
  serveur. Routes admin protégées par l'extracteur `AdminUser`.
- **Admin sur `/kfp-admin`**, connexion sur `/login`, structure reprise de
  cbdsiv / notaire-martin. Édition champ par champ à la sortie du champ.
- **shadcn + lucide pour l'admin uniquement**, isolés du site public (JS, CSS,
  garde-fou ESLint).
- **Pagination numérotée avec total dans l'admin** (curseur sur le site).
- **Liens produit ↔ catégorie hérités** (`inherited`) recalculés par l'API.
- **Revalidation du cache du site** par server action après chaque
  modification dans l'admin (`expire: 0` : jamais de prix périmé servi).
- **Photos sans bundle externe** : crate `crates/media` (générique, ≈ Vich + Liip),
  libwebp pour l'encodage, `fast_image_resize` pour le redimensionnement.
  Tout le traitement côté API (y compris pour les imports), WebP ≤ 100 Ko.
- **Rangement des fichiers sur 3 niveaux de 99 entrées** (`dir_1/dir_1/dir_1/`…),
  indépendant du métier (un fichier n'est jamais déplacé), compteur global
  sous verrou de fichier (sûr entre l'API et un import lancé en parallèle).
  Remplace un premier rangement par chemin de catégorie, abandonné : il
  aurait fallu déplacer les fichiers à chaque changement de catégorie.
- **Vignettes `product_card` générées à l'upload**, et à la demande si
  absentes. Photos servies avec un cache d'un an (`immutable`).
- **Clippy** dans l'image de dev de l'API (`iclippy`) : zéro avertissement.
- **Tests** : `Makefile` comme point d'entrée, environnement de test Docker
  séparé et versionné (`compose.test.yaml`, `.env.test`). `#[sqlx::test]` +
  tower `oneshot` pour l'API (vraie base, sans serveur HTTP), Vitest +
  Testing Library pour le front, Playwright pour les E2E, k6 pour la
  charge. Couverture : `cargo-llvm-cov` et `@vitest/coverage-v8` (LCOV).
- **Construction du routeur extraite dans `api::app::router`**, pour que les
  tests d'intégration appellent l'API complète en mémoire.
- **Fichiers uploadés dans `media/` à la racine**, hors du code, montés dans
  le conteneur de l'api (bind mount) : même fonctionnement en dev et en
  prod, où ils survivent aux déploiements.
- **Code de l'API dans une lib** (`src/lib.rs`) : les binaires (fixtures,
  imports) réutilisent le même code que le serveur.
- **CI GitHub Actions** : `tests.yml` (jobs `quality` et `tests`) obligatoire
  avant merge sur `main`, sans les tests de charge ; `autodeploy.yml`
  manuel (images `ghcr.io` + SSH), repris de notaire-martin.
- **Images de prod séparées** (`Dockerfile.prod`, en deux étapes) : l'API
  n'embarque que son binaire, le front que son build et ses dépendances de
  production. Les images de dev ne sont pas touchées.
- **Front de prod buildé contre l'API de prod** (prérendu avec les vraies
  données) ; premier déploiement explicite (`first_deploy`, API temporaire
  sur base vide) plutôt que détecté, pour qu'une panne de l'API ne déploie
  jamais un site vide.
- **Pas de proxy propre au site en prod** : labels Traefik directement sur
  `api` (`/api`, préfixe retiré) et `front` (le reste), sur un seul domaine.
  Un intermédiaire de moins, pas de CORS préalable, une image de moins.
