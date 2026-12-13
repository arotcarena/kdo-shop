# Image de dev : toolchain Rust stable officielle sur Debian slim
FROM rust:1-slim

# Passés depuis compose.yaml (valeurs lues dans le .env)
ARG USER_UID=1000
ARG USER_GID=1000

# Utilisateur non-root avec le même UID/GID que l'hôte
RUN groupadd --gid ${USER_GID} dev \
    && useradd --uid ${USER_UID} --gid ${USER_GID} --create-home dev

# Clippy : le linter officiel de Rust (`cargo clippy`). Installé en root,
# comme la toolchain de l'image (dans /usr/local/rustup)
RUN rustup component add clippy

# Couverture de code des tests (`cargo llvm-cov`) : instrumentation LLVM.
# Compilé une fois ici, mis en cache dans une couche de l'image.
RUN rustup component add llvm-tools-preview \
    && cargo install cargo-llvm-cov --locked --version 0.9.4

# Les artefacts de compilation vont hors du bind mount (dans un volume nommé)
ENV CARGO_TARGET_DIR=/cargo-target

# On crée les dossiers qui recevront les volumes nommés et on les donne à "dev".
# Au premier montage, Docker copie ces permissions dans le volume vide.
RUN mkdir -p /cargo-target /usr/local/cargo/registry /app \
    && chown -R dev:dev /cargo-target /usr/local/cargo/registry /app

USER dev
WORKDIR /app
