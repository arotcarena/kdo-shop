# Point d'entrée des tests. `make` ou `make help` pour la liste.
#
# Tout tourne dans Docker, dans l'environnement de TEST (compose.test.yaml,
# .env.test) : séparé du dev, jamais de données de dev modifiées. Mêmes
# commandes en local et en CI (non interactives, code de sortie ≠ 0 en cas
# d'échec). Voir la section « Tests » du README.

.DEFAULT_GOAL := help
.PHONY: help lint lint-api lint-front test-all test test-front test-unit test-api-unit test-front-unit test-api-integration \
        test-front-components test-e2e test-perf coverage coverage-api coverage-front \
        test-deps test-deps-front test-deps-e2e test-env-down

# Les fichiers créés dans les conteneurs appartiennent à l'utilisateur courant
export USER_UID ?= $(shell id -u)
export USER_GID ?= $(shell id -g)

# Volumes de cache (compilation, crates, paquets) partagés avec le dev :
# créés s'ils n'existent pas (CI), sans effet sinon
CACHE_VOLUMES := kdo-shop_api-target kdo-shop_api-cargo-registry kdo-shop_front-pnpm-store
$(shell for volume in $(CACHE_VOLUMES); do docker volume inspect $$volume >/dev/null 2>&1 || docker volume create $$volume >/dev/null; done)

TEST       := docker compose -f compose.test.yaml
UP         := $(TEST) up -d --wait --wait-timeout 900
# Conteneur jetable sans service démarré (tests unitaires : aucune base)
API_ALONE  := $(TEST) run --rm --no-deps -T api-test
FRONT      := $(TEST) run --rm --no-deps -T front-test
# Conteneur jetable avec la base de test (démarrée et prête si besoin)
API_DB     := $(TEST) run --rm -T api-test

help: ## Liste des commandes
	@grep -E '^[a-z0-9-]+:.*## ' $(MAKEFILE_LIST) | awk -F ':.*## ' '{printf "  \033[36m%-24s\033[0m %s\n", $$1, $$2}'

# --- Qualité -----------------------------------------------------------------

lint: ## Qualité du code : Clippy (API) et ESLint (front), en parallèle
	$(MAKE) --no-print-directory --output-sync=target -j2 lint-api lint-front

lint-api: ## API : Clippy sur tout le workspace, tests compris ; un avertissement fait échouer
	$(API_ALONE) cargo clippy --workspace --all-targets -- -D warnings

lint-front: ## Front : ESLint
	$(FRONT) pnpm lint

# --- Suites -----------------------------------------------------------------

# Suites indépendantes lancées en parallèle, sorties regroupées par suite
PARALLEL   := $(MAKE) --no-print-directory --output-sync=target -j4

test-all: ## Absolument tout : suite fonctionnelle puis charge (après, pas en même temps : même base)
	$(MAKE) --no-print-directory test
	$(MAKE) --no-print-directory test-perf

test: ## Toute la suite fonctionnelle (unitaires, intégration, composants, E2E), hors charge
	@# Crates téléchargées AVANT les deux cargo en parallèle : ils partagent le
	@# cache des crates, mais pas le verrou de cargo (hors du volume). Sur un
	@# cache vide (CI), ils décompresseraient la même crate en même temps.
	$(API_ALONE) cargo fetch --locked
	$(PARALLEL) test-api-unit test-front-unit test-api-integration test-front-components
	$(MAKE) --no-print-directory test-e2e

test-unit: ## Tous les tests unitaires (API + front, en parallèle), sans aucun service
	$(PARALLEL) test-api-unit test-front-unit

test-api-unit: ## API : tests unitaires (cargo test --lib), sans base
	$(API_ALONE) cargo test --workspace --lib

test-front-unit: ## Front : tests unitaires (Vitest, fonctions pures)
	$(FRONT) pnpm test:unit

test-api-integration: ## API : tests d'intégration et fonctionnels (HTTP en mémoire + PostgreSQL de test)
	$(API_DB) cargo test --test api

test-front-components: ## Front : tests de composants (Vitest + Testing Library)
	$(FRONT) pnpm test:components

test-front: ## Front : unitaires et composants, en un seul passage de Vitest
	$(FRONT) pnpm test

test-e2e: ## E2E : navigateur → front → API → base (Playwright)
	$(UP) --force-recreate api-test
	@# Catalogue et fichiers remis à l'état des fixtures (déterministe)
	$(TEST) exec -T api-test cargo run -q --bin fixtures
	@# Front redémarré : aucun cache Next d'un lancement précédent
	$(UP) --force-recreate front-test
	$(TEST) run --rm -T -e CI e2e sh -c "npm install --no-audit --no-fund --prefer-offline --silent && npx playwright test"

test-perf: ## Charge : k6 contre l'API en release (20 000 produits). Indépendant des autres suites
	@mkdir -p perf/results
	$(UP) --force-recreate api-perf
	$(TEST) run --rm -T k6 run --quiet --summary-export results/summary.json catalog.js; \
	  status=$$?; $(TEST) stop api-perf; exit $$status

# --- Couverture ---------------------------------------------------------------

coverage: coverage-api coverage-front ## Couverture de code (API + front)

# Hors outils de lancement (fixtures, main.rs), qui fausseraient le pourcentage
COVERAGE_IGNORE := --ignore-filename-regex '(src/bin/|src/main\.rs)'

coverage-api: ## API : couverture (unitaires + intégration) → api/application/coverage/
	@# Compilation incrémentale : seules les mesures précédentes sont effacées
	@# (par défaut, cargo llvm-cov efface aussi tout ce qui est compilé)
	$(API_DB) sh -c "cargo llvm-cov clean --profraw-only \
	  && cargo llvm-cov --no-clean --workspace $(COVERAGE_IGNORE) --html --output-dir coverage \
	  && cargo llvm-cov report --workspace $(COVERAGE_IGNORE) --lcov --output-path coverage/lcov.info \
	  && cargo llvm-cov report --workspace $(COVERAGE_IGNORE) --summary-only"

coverage-front: ## Front : couverture (unitaires + composants) → front/application/coverage/
	$(FRONT) pnpm test:coverage

# --- Environnement ------------------------------------------------------------

test-deps: test-deps-front test-deps-e2e ## Installe les dépendances des tests (CI, ou après un changement de lockfile)

test-deps-front: ## Dépendances du front (lint, tests Vitest)
	$(FRONT) pnpm install --frozen-lockfile

test-deps-e2e: ## Dépendances des tests E2E (Playwright)
	$(TEST) run --rm --no-deps -T --entrypoint "" e2e-deps npm ci --no-audit --no-fund

test-env-down: ## Arrête l'environnement de test (base et fichiers de test effacés)
	$(TEST) down --remove-orphans
