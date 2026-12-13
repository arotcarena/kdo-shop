# Lance l'API en arrière-plan dans le conteneur api (logs dans /tmp/api.log du conteneur)
_kdo_start_api="docker compose exec -d api sh -c 'cargo run > /tmp/api.log 2>&1'"

# Démarre les conteneurs, l'API (en arrière-plan) puis le front (au premier plan)
alias istart="docker compose up -d && $_kdo_start_api && docker compose exec front pnpm dev"

# Relance l'API (après une modification du code Rust) : redémarre le conteneur
# pour arrêter l'ancienne instance, puis la relance en arrière-plan
alias iapi="docker compose restart api && $_kdo_start_api"

# Suit les logs de l'API lancée en arrière-plan (compilation comprise)
alias iapilogs="docker compose exec api tail -f /tmp/api.log"

alias icargo="docker compose exec api cargo"

alias ipnpm="docker compose exec front pnpm"

# Clippy (linter Rust) sur toute l'API : crates internes (crates/*) et tests compris
alias iclippy="docker compose exec api cargo clippy --workspace --all-targets"

alias ilint="ipnpm lint"

ici
test