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
| `api/`  | **Base définitive.** On la construit proprement pour la réutiliser telle quelle. Modèle de données complet (catalogue + commandes + users), routes du catalogue, authentification, routes d'administration, fixtures. |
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

Volontairement pas encore fait (prévu plus tard) : filtres, panier, checkout,
photos des produits et des catégories, gestion des users dans l'admin
(profil, changement de mot de passe, mot de passe oublié), refresh token.

Le design reste **volontairement minimal** : cards très simples pour les
listings, et pour les pages show un affichage brut des champs.

## Structure du projet

```
rust-shop/
├── compose.yaml        # Les services Docker de dev (api, database, front)
├── .env                # TOUTES les variables d'environnement (UID/GID, Postgres, RUST_LOG, CORS, URLs de l'API…), non versionné
├── bash_aliases.sh     # Raccourcis pour lancer les commandes dans les conteneurs
├── api/
│   ├── Dockerfile      # Image de dev Rust
│   └── application/    # Le projet Cargo (monté dans /app dans le conteneur)
└── front/
    ├── Dockerfile      # Image de dev Node + pnpm
    └── application/    # Le projet Next.js (monté dans /app dans le conteneur)
```

Chaque partie suit le même schéma : un `Dockerfile` à la racine du dossier et le
code dans `application/`. Seul `application/` est monté dans le conteneur, ce
qui garde le code séparé de la configuration Docker.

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

- Image `rust:1-slim` (toolchain stable officielle).
- `CARGO_TARGET_DIR=/cargo-target` : la compilation se fait **hors du bind
  mount**, dans un volume nommé (`api-target`). C'est plus rapide et le dossier
  du code reste propre.
- `api-cargo-registry` : un volume qui sert de cache des crates téléchargées.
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
| **tokio**   | Runtime async : exécute les `async fn`, fournit les I/O réseau. Indispensable à axum. `#[tokio::main]` démarre le runtime.                                                                              |
| **sqlx**    | Accès à la base en **SQL écrit à la main**, async. Pool de connexions et migrations intégrés.                                                                                                       |
| **PostgreSQL** | Base de données. Elle gère sans difficulté des dizaines de millions de lignes avec de bons index.                                                                                     |
| **serde / serde_json** | Conversion structs Rust ↔ JSON (`#[derive(Serialize, Deserialize)]`), utilisée par le type `Json` d'axum. Le code est généré à la compilation, ce qui rend la conversion très rapide. |
| **uuid / chrono** | Types Rust pour les colonnes `UUID` et `TIMESTAMPTZ` (features `uuid` et `chrono` de sqlx).                                                                                      |
| **tracing** | Logs structurés. Le niveau est piloté par `RUST_LOG` dans `.env` (`info` par défaut).                                                                                                          |
| **tower-http** | Middlewares HTTP. Pour l'instant uniquement le **CORS**, pour que le navigateur appelle l'API directement.                                                                               |
| **argon2** | Hash des mots de passe (argon2id). Compilé en mode optimisé même en dev (`[profile.dev.package.argon2]`) : sinon une connexion prendrait plusieurs secondes. |
| **jsonwebtoken** | Tokens JWT (HS256) de l'authentification. Backend crypto `rust_crypto`.                                                                                                           |

Le build de production (`cargo build --release`) est réglé pour la vitesse
d'exécution : `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`.

### Organisation du code

```
api/application/
├── build.rs              # Recompile quand une migration est ajoutée
├── migrations/           # Migrations SQL versionnées (<timestamp>_<nom>.sql)
└── src/
    ├── main.rs           # Démarrage : logs, pool, migrations, CORS, routeur, serveur
    ├── state.rs          # AppState : état partagé (pool PgPool, clés JWT)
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
    └── purchases/        # Commandes (modèle + repository, pas encore de routes)
```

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
| GET     | `/categories/{slug}` | Une `Category` (ShowContent + `parent` + `children` directs), 404 si inconnue |
| GET     | `/categories/{slug}/products` | `{ items: ProductCard[], nextCursor }`, paginé comme `/users`. Liste vide si le slug est inconnu |
| GET     | `/products/{slug}` | Un `Product` (ShowContent + `price` + `categories` directes), 404 s'il n'existe pas |

Routes d'administration : toutes exigent `Authorization: Bearer <token>` d'un
utilisateur `ROLE_ADMIN` (401 sans token valide, 403 sans le rôle).

| Méthode | Route | Réponse |
| ------- | ----- | ------- |
| GET     | `/admin/users` | `{ items: User[], nextCursor }`, paginé par curseur (`?limit=`, `?after=`) |
| GET     | `/admin/users/{id}` | Un `User` (`id`, `email`, `roles`, dates) |
| GET     | `/admin/products` | `{ items, totalItems }`, `?page=`, `?itemsPerPage=` (20 par défaut, 100 max), `?search=` (contient, sur la désignation). Du plus récent au plus ancien. Prix brut (remise même expirée) |
| POST    | `/admin/products` | `{ designation }` → 201 `{ id }`. Slug déduit de la désignation (suffixé s'il est pris), prix 0 |
| GET     | `/admin/products/{id}` | ShowContent + `price` + `categoryIds` (catégories directes) |
| PATCH   | `/admin/products/{id}` | N'importe quel sous-ensemble de `slug`, `designation`, `shortDescription`, `longDescription`, `metaTitle`, `metaDescription`, `priceStandard`, `priceDiscount` (`null` = pas de remise), `priceDiscountExpiresAt` (`null` = sans fin), `categoryIds`. Renvoie le produit à jour |
| DELETE  | `/admin/products/{id}` | 204 |
| GET     | `/admin/categories` | `{ items, totalItems }`, mêmes paramètres, tri par désignation |
| POST    | `/admin/categories` | `{ designation, parentId? }` → 201 `{ id }` |
| GET     | `/admin/categories/{id}` | ShowContent + `parentId` |
| PATCH   | `/admin/categories/{id}` | Sous-ensemble de `slug`, `designation`, descriptions, meta, `parentId` (`null` = racine). 422 si le parent est la catégorie elle-même ou une de ses descendantes |
| DELETE  | `/admin/categories/{id}` | 204 ; **409** si elle a des sous-catégories |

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
| `Category` | `categories` | `parent_id` (ManyToOne, NULL = racine) ; les `children` sont l'inverse via l'index sur `parent_id`. |
| `Product` | `products` + `product_categories` | ManyToMany avec Category via `product_categories` (colonne `inherited`, voir plus bas). |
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
```

- ⚠️ **Vide les tables du catalogue** (`categories`, `products`,
  `product_categories`) avant de les remplir. Les commandes ne sont pas
  touchées.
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
│   ├── catalog/               # ProductCardItem, PriceTag, LoadMoreProducts
│   └── admin/                 # TOUT le front de l'admin
│       ├── admin.css          # Tailwind + thème shadcn, admin uniquement
│       ├── ui/                # Composants shadcn
│       ├── common/            # FormField(WithValidation), ConfirmationDialog, fil d'Ariane…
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
    ├── format.ts              # Formatage des prix
    └── admin/                 # Admin : token/cookie, session (serveur), adminRequest,
                               #   revalidation, requêtes TanStack, types, hooks, cn()
```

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

Côté front :

10. **Server Components + `'use cache'`** pour tout ce qui s'affiche au premier
    rendu. Les appels client (TanStack Query) sont réservés aux interactions.
11. **Le moins de JS possible côté client** : `"use client"` uniquement sur les
    feuilles interactives. Les providers ne sont posés que là où on en a besoin.
    Aucune librairie UI ou d'icônes.
12. **Lire `params` dans un `<Suspense>`** et précharger les liens importants
    (`prefetch={true}`).
13. **État partagé sans re-rendu global** (jotai), jamais de Context pour un
    état qui change souvent.
14. **L'admin ne doit rien coûter au site public** : code et CSS de l'admin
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
