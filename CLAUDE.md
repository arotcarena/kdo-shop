# Instructions pour les agents IA

Le fonctionnement du projet (architecture, conventions, performance, tests)
est décrit dans le `README.md`. Le lire avant toute modification. La
performance est le critère n°1 : voir « Règles de performance ».

Pour le front, lire aussi `front/application/AGENTS.md` (Next.js 16 : se
référer à la doc embarquée dans `node_modules/next/dist/docs/`).

## Tests

Tout passe par le `Makefile` (`make help`), dans l'environnement de test
Docker (`compose.test.yaml`, `.env.test`) : **ne jamais lancer de tests
contre la base ou les fichiers de dev**.

| Commande | Suite | Durée mesurée |
| --- | --- | --- |
| `make test-unit` | Unitaires API + front, sans aucun service | 3 s |
| `make test-api-unit` / `make test-front-unit` | Unitaires d'un seul côté | 1 à 2 s |
| `make test-api-integration` | API : HTTP en mémoire + PostgreSQL de test | 2 à 8 s |
| `make test-front-components` | Composants React (Vitest + Testing Library) | 2 s |
| `make test-front` | Front : unitaires et composants ensemble | 2 s |
| `make test-e2e` | Navigateur → front → API → base (Playwright) | 28 s |
| `make test` | Toute la suite fonctionnelle, hors charge | 33 à 44 s |
| `make test-perf` | Charge (k6, API en release) | ~40 s (+ ~1 min 15 de compilation release si le code de l'API a changé) |
| `make test-all` | Tout : suite fonctionnelle puis charge | ~80 s |
| `make coverage` | Couverture API + front | ~10 s |
| `make lint` | Clippy (`-D warnings`) + ESLint, comme le job `quality` de la CI | ~10 s |

Où écrire les tests (voir la section « Tests » du README pour le détail) :

- **Rust, unitaire** : `#[cfg(test)] mod tests` dans le fichier testé.
- **API, intégration** : `api/application/tests/api/<domaine>.rs`, déclaré
  dans `tests/api/main.rs`, avec `#[sqlx::test]` (base jetable par test) et
  `support::TestApp` (API appelée en mémoire). Tester par HTTP les
  comportements observables, pas les détails internes.
- **Front, unitaire** : `*.test.ts` à côté du fichier (fonctions pures).
- **Front, composant** : `*.test.tsx` à côté du composant (Testing Library,
  requêtes par rôle et nom accessible). Les Server Components async ne sont
  pas testables avec Vitest : les couvrir en E2E.
- **E2E** : `e2e/tests/*.spec.ts`, sur les données des fixtures.
- **Charge** : `perf/*.js` (k6), avec des seuils qui échouent en cas de régression.

## Règles permanentes

Ces règles s'appliquent dès maintenant. Ce qu'on teste, et à quel niveau :
section « Politique de tests » du README. En particulier : **aucun nouveau
test pour l'admin** (front et routes `/admin/*` de l'API), sauf
l'authentification et l'accès (toute nouvelle route `/admin/*` va dans la
liste de `tests/api/auth.rs`). E2E et charge : reportés.

- Toute nouvelle fonctionnalité doit systématiquement être accompagnée des
  tests pertinents.
- Toute modification d'une fonctionnalité existante doit entraîner la mise à
  jour ou l'ajout des tests concernés.
- Toute correction de bug doit, lorsque c'est possible, être accompagnée d'un
  test de non-régression reproduisant le problème (vérifier qu'il échoue
  sans la correction).
- Les tests unitaires doivent être rejoués très régulièrement pendant le
  développement, tant que leur exécution reste rapide (`make test-unit`).
- Les tests directement concernés par une modification doivent être exécutés
  avant de considérer celle-ci comme terminée.
- La suite complète de tests fonctionnels (unitaires, intégration,
  composants et E2E : `make test`) doit être rejouée après chaque nouvelle
  fonctionnalité importante.
- Les tests de performances (`make test-perf`) doivent être rejoués après les
  modifications susceptibles d'affecter significativement les performances.
- Aucun test existant ne doit être supprimé, désactivé ou artificiellement
  assoupli dans le seul but de faire passer la suite.
- Une fonctionnalité ne doit pas être considérée comme terminée tant que les
  tests pertinents ne passent pas.

L'objectif permanent est de maximiser la couverture utile du code et des
comportements de l'application, sans multiplier les tests redondants,
fragiles ou dépourvus de valeur. Ne pas chercher à atteindre artificiellement
un pourcentage de couverture au détriment de la qualité des tests.
