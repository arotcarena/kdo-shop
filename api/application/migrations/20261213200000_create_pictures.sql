-- Photos des produits (plusieurs, ordonnées) et des catégories (petite et grande).
--
-- Le fichier lui-même est sur le disque (MEDIA_DIR) : la table ne garde que
-- son chemin relatif (`file`), comme VichUploader.

CREATE TABLE pictures (
    id         UUID        PRIMARY KEY DEFAULT uuidv7(),
    -- Product.pictures (OneToMany) : NULL pour une photo de catégorie
    product_id UUID        REFERENCES products (id) ON DELETE CASCADE,
    -- Nom du fichier d'origine, tel qu'envoyé (affiché dans l'admin)
    name       TEXT        NOT NULL,
    alt        TEXT        NOT NULL DEFAULT '',
    -- Chemin relatif du WebP enregistré : bien-etre/cosmetique/part_1/creme-k3x9a2bq.webp
    file       TEXT        NOT NULL,
    -- Taille du fichier, en octets
    size       INTEGER     NOT NULL CHECK (size >= 0),
    -- Ordre des photos d'un produit : 1, 2, 3… sans trou (la 1 est sur la card)
    position   INTEGER     NOT NULL DEFAULT 1 CHECK (position >= 1),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Photos d'un produit dans l'ordre (product_show), et sa photo principale
-- (cards : `ORDER BY position LIMIT 1`). INCLUDE : la card lit file et alt
-- directement dans l'index, sans aller dans la table (index-only scan).
CREATE INDEX pictures_product_position_idx ON pictures (product_id, position) INCLUDE (file, alt)
    WHERE product_id IS NOT NULL;

-- Category.smallPicture / largePicture (OneToOne). Supprimer la photo vide
-- le champ. Index uniques : une photo n'appartient qu'à une catégorie, et la
-- suppression d'une photo retrouve sa catégorie par index.
ALTER TABLE categories
    ADD COLUMN small_picture_id UUID REFERENCES pictures (id) ON DELETE SET NULL,
    ADD COLUMN large_picture_id UUID REFERENCES pictures (id) ON DELETE SET NULL;

CREATE UNIQUE INDEX categories_small_picture_unique ON categories (small_picture_id) WHERE small_picture_id IS NOT NULL;
CREATE UNIQUE INDEX categories_large_picture_unique ON categories (large_picture_id) WHERE large_picture_id IS NOT NULL;
