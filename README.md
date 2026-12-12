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

## Statut des différentes parties

| Partie  | Statut                                                                                                                                                                      |
| ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `api/`  | **Base définitive.** On la construit proprement pour la réutiliser telle quelle.                                                                                             |
| `front/` | Front **Next.js** (App Router, TypeScript). Pour l'instant une seule page qui affiche des users.                                                                            |

## Structure du projet

```
rust-shop/
├── compose.yaml        # Les services Docker de dev (api, database, front)
├── .env                # Variables d'environnement (UID/GID, RUST_LOG, identifiants Postgres…), non versionné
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
  `create-next-app`. Le code est dans `src/app/` (`layout.tsx`, `page.tsx`).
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
- Front : `ipnpm dev` → http://localhost:3000
- Base : `localhost:5432` depuis l'hôte, `database:5432` depuis les conteneurs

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

### Organisation du code

```
api/application/
├── build.rs              # Recompile quand une migration est ajoutée
├── migrations/           # Migrations SQL versionnées (<timestamp>_<nom>.sql)
└── src/
    ├── main.rs           # Démarrage : logs, pool, migrations, routeur, serveur
    ├── state.rs          # AppState : état partagé (le pool PgPool)
    ├── error.rs          # AppError → réponse HTTP JSON, `?` utilisable partout
    ├── pagination.rs     # Pagination par curseur réutilisable (CursorParams, Page<T>)
    └── users/            # Un dossier par domaine métier
        ├── mod.rs        # Le routeur du domaine
        ├── model.rs      # Structs exposées par l'API
        ├── repository.rs # TOUTES les requêtes SQL du domaine
        └── handlers.rs   # Handlers HTTP : extraient les paramètres, appellent le repository
```

- **Un module par domaine métier** (`users`, puis `products`, `orders`…), chacun
  avec le même découpage. Chaque domaine expose son `router()`, fusionné dans
  `main.rs`.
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
