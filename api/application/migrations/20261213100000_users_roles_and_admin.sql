-- Users : email (identifiant unique), mot de passe hashé, rôles.
-- Le prénom et le nom ne font plus partie du modèle.
ALTER TABLE users
    DROP COLUMN first_name,
    DROP COLUMN last_name,
    -- Rôles à la Symfony : 'ROLE_ADMIN'… Tableau Postgres, lu en une colonne.
    ADD COLUMN roles TEXT[] NOT NULL DEFAULT '{}';

-- Liens produit ↔ catégorie hérités.
-- Un produit est lié à ses catégories choisies dans l'admin (inherited = false)
-- ET, automatiquement, à tous leurs ancêtres (inherited = true), pour que la
-- liste d'une catégorie parente montre aussi les produits de ses
-- sous-catégories sans requête récursive à la lecture.
-- L'admin n'affiche et ne modifie que les liens directs ; l'API recalcule les
-- liens hérités à chaque changement (catégories d'un produit, parent d'une
-- catégorie, suppression d'une catégorie).
ALTER TABLE product_categories
    ADD COLUMN inherited BOOLEAN NOT NULL DEFAULT false;

-- Recherche « contient » (ILIKE '%…%') dans l'admin : un index B-tree classique
-- ne sert pas pour un motif qui commence par %. Les index trigrammes (pg_trgm)
-- si, et restent rapides sur des centaines de milliers de lignes.
CREATE EXTENSION IF NOT EXISTS pg_trgm;
CREATE INDEX products_designation_trgm_idx ON products USING gin (designation gin_trgm_ops);
CREATE INDEX categories_designation_trgm_idx ON categories USING gin (designation gin_trgm_ops);
