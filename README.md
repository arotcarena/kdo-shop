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
| `api/`  | **Base définitive.** On la construit proprement pour la réutiliser telle quelle. Modèle de données complet (catalogue + commandes), routes du catalogue, fixtures.          |
| `front/` | Front **Next.js** (App Router, TypeScript). Catalogue en lecture : accueil, menu des catégories, pages catégorie et produit.                                               |

## Périmètre actuel et suite

Fait :

- Page d'accueil (titre « Accueil », vide pour l'instant).
- Menu des catégories : header sur desktop, drawer sur mobile (voir
  [Menu des catégories](#menu-des-catégories)).
- Page **category_show** (`/categorie/{slug}`) : infos de la catégorie, ses
  sous-catégories, ses produits en cards (bouton « Voir plus »).
- Page **product_show** (`/produit/{slug}`) : infos du produit, prix, catégories.

Volontairement pas encore fait (prévu plus tard) : filtres, panier, checkout,
photos des produits et des catégories, back-office.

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

istart                   # docker compose up -d
icargo <cmd>             # cargo dans le conteneur api   (ex : icargo run)
ipnpm <cmd>              # pnpm dans le conteneur front  (ex : ipnpm dev)
```

- API : `icargo run` → http://localhost:8080
- Fixtures : `icargo run --bin fixtures` (voir [Fixtures](#fixtures))
- Front : `ipnpm dev` → http://localhost:3000
- Base : `localhost:5432` depuis l'hôte, `database:5432` depuis les conteneurs

> L'API doit tourner pour que le front affiche quelque chose, **y compris
> pendant `ipnpm build`** : le build prérend les pages à partir de l'API.

### Variables d'environnement

| Variable              | Service | Défaut                  | Rôle                                                                     |
| --------------------- | ------- | ----------------------- | ------------------------------------------------------------------------ |
| `DATABASE_URL`        | api     | (dans `.env`)           | Connexion à Postgres                                                      |
| `RUST_LOG`            | api     | `info`                  | Niveau de logs                                                            |
| `CORS_ORIGINS`        | api     | `http://localhost:3000` | Origines autorisées à appeler l'API depuis le navigateur (séparées par `,`) |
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

Le build de production (`cargo build --release`) est réglé pour la vitesse
d'exécution : `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`.

### Organisation du code

```
api/application/
├── build.rs              # Recompile quand une migration est ajoutée
├── migrations/           # Migrations SQL versionnées (<timestamp>_<nom>.sql)
└── src/
    ├── main.rs           # Démarrage : logs, pool, migrations, CORS, routeur, serveur
    ├── state.rs          # AppState : état partagé (le pool PgPool)
    ├── error.rs          # AppError → réponse HTTP JSON, `?` utilisable partout
    ├── pagination.rs     # Pagination par curseur réutilisable (CursorParams, Page<T>)
    ├── show_content.rs   # ShowContent : champs communs produit/catégorie (≈ trait Symfony)
    ├── shipping.rs       # Modes de livraison : grilles de prix en dur
    ├── bin/
    │   └── fixtures.rs   # Fixtures du catalogue (`cargo run --bin fixtures`)
    ├── users/            # Un dossier par domaine métier
    │   ├── mod.rs        # Le routeur du domaine
    │   ├── model.rs      # Structs exposées par l'API (≈ entités)
    │   ├── repository.rs # TOUTES les requêtes SQL du domaine
    │   └── handlers.rs   # Handlers HTTP : extraient les paramètres, appellent le repository
    ├── categories/       # Arbre des catégories, category_show
    ├── products/         # Produits d'une catégorie, product_show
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
| GET     | `/users`      | `{ items: User[], nextCursor: uuid \| null }`, paginé : `?limit=` (50 par défaut, 100 max) et `?after=<nextCursor>` |
| GET     | `/users/{id}` | Un `User`, 404 s'il n'existe pas, 400 si l'id n'est pas un UUID              |
| GET     | `/categories` | **Toutes** les catégories à plat `{ id, parentId, slug, designation }[]`, triées par désignation (pour le menu, pas de pagination : quelques centaines au plus) |
| GET     | `/categories/{slug}` | Une `Category` (ShowContent + `parent` + `children` directs), 404 si inconnue |
| GET     | `/categories/{slug}/products` | `{ items: ProductCard[], nextCursor }`, paginé comme `/users`. Liste vide si le slug est inconnu |
| GET     | `/products/{slug}` | Un `Product` (ShowContent + `price` + `categories`), 404 s'il n'existe pas |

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
- **Mots de passe** : uniquement un hash (argon2), dans `password_hash`. Cette
  colonne n'est **jamais** lue par les requêtes de lecture, et n'est pas
  présente dans la struct `User`.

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
| `ShowContentTrait` | colonnes dans `categories` et `products` | `slug` (unique), `designation`, `short_description`, `long_description`, `meta_title`, `meta_description`, `created_at`, `updated_at`. En Rust : la struct `ShowContent`, embarquée avec `#[sqlx(flatten)]` + `#[serde(flatten)]` (Rust compose au lieu d'hériter). |
| `Category` | `categories` | `parent_id` (ManyToOne, NULL = racine) ; les `children` sont l'inverse via l'index sur `parent_id`. |
| `Product` | `products` + `product_categories` | ManyToMany avec Category via `product_categories`. |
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

`/categories/{slug}/products` liste les produits **liés directement** à la
catégorie. Pour qu'un produit apparaisse aussi dans les catégories parentes,
on le lie **aussi à tous ses ancêtres** à l'écriture (c'est ce que font les
fixtures). La lecture reste ainsi un simple parcours d'index, sans requête
récursive. Le back-office devra respecter cette règle.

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
  `product_categories`) avant de les remplir. Les users et les commandes ne
  sont pas touchés.
- Arbre de catégories **sur 4 niveaux** (ex. Maison > Décoration > Bougies >
  Bougies parfumées), pour tester l'affichage des sous-catégories,
  sous-sous-catégories, etc. « Gastronomie » est une racine sans enfant.
- Produits répartis dans les catégories feuilles, liés aussi à leurs ancêtres.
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
  pour les catégories, `'minutes'` pour ce qui contient des prix. Des
  `cacheTag` sont posés pour invalider à la demande (`revalidateTag`) quand le
  back-office existera.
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
  déduits du schéma). Installés au premier formulaire (checkout).

### Panier (prévu)

- Stocké **dans le `localStorage`**, uniquement les **ids et quantités**.
- Le front récupère les données complètes (désignation, prix…) **une fois par
  chargement de page**, en un seul appel à l'API pour tous les produits du
  panier.

### UI : aucune librairie

- **Aucune librairie de composants UI ni d'icônes.** Les composants sont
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

### Organisation du code

```
front/application/src/
├── app/                       # Routes (App Router)
│   ├── layout.tsx             # Header + <main>
│   ├── page.tsx               # Accueil
│   ├── not-found.tsx
│   ├── categorie/[slug]/page.tsx  # category_show
│   └── produit/[slug]/page.tsx    # product_show
├── components/                # Composants métier
│   ├── Header.tsx             # Server Component : lit l'arbre en cache
│   ├── menu/                  # DesktopMenu, MobileMenu, CategoryLevel (client)
│   └── catalog/               # ProductCardItem, PriceTag, LoadMoreProducts
├── ui/                        # Composants UI génériques faits main
│   └── icons/                 # Icônes SVG faites main
└── lib/
    ├── api/                   # Wrappers fetch (server / client) + types de l'API
    ├── catalog.ts             # Lectures du catalogue en 'use cache'
    ├── query-client.tsx       # QueryProvider (TanStack, singleton)
    ├── routes.ts              # Construction des URLs
    └── format.ts              # Formatage des prix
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
