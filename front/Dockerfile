# Image de dev : Node.js LTS sur Debian slim
FROM node:24-slim

# Passés depuis compose.yaml (valeurs lues dans le .env)
ARG USER_UID=1000
ARG USER_GID=1000

# L'image node fournit déjà un utilisateur "node" (UID/GID 1000).
# On lui donne le même UID/GID que l'hôte pour que les fichiers créés
# dans le bind mount (node_modules, fichiers générés par Next.js...) t'appartiennent.
# On crée aussi le dossier qui recevra le volume nommé du store pnpm.
RUN groupmod --gid ${USER_GID} node \
    && usermod --uid ${USER_UID} --gid ${USER_GID} node \
    && mkdir -p /app /home/node/.local/share/pnpm/store \
    && chown -R node:node /app /home/node

# pnpm via corepack (fourni avec Node) : "corepack enable" crée la commande
# pnpm (besoin d'être root), et on coupe la question "voulez-vous télécharger ?"
ENV COREPACK_ENABLE_DOWNLOAD_PROMPT=0
RUN corepack enable pnpm

USER node
WORKDIR /app

# Télécharge pnpm dès le build (sinon ce serait au premier lancement).
# Le "pnpm --version" force aussi le téléchargement du binaire natif de pnpm,
# que pnpm ne récupère sinon qu'à sa première exécution.
RUN corepack prepare pnpm@latest --activate \
    && pnpm --version
