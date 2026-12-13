-- Catalogue : catégories (arborescentes), produits, et la table de liaison.
--
-- Les champs "ShowContent" (slug, designation, descriptions, meta…) sont
-- répétés dans chaque table qui en a besoin : c'est l'équivalent SQL d'un trait
-- Doctrine (les colonnes sont dans la table, pas dans une table séparée).

CREATE TABLE categories (
    id                UUID        PRIMARY KEY DEFAULT uuidv7(),
    -- ManyToOne vers la catégorie parente (NULL = catégorie racine).
    -- ON DELETE RESTRICT : on ne supprime pas une catégorie qui a des enfants.
    parent_id         UUID        REFERENCES categories (id) ON DELETE RESTRICT,
    -- ShowContent
    slug              TEXT        NOT NULL,
    designation       TEXT        NOT NULL,
    short_description TEXT        NOT NULL,
    long_description  TEXT        NOT NULL,
    meta_title        TEXT        NOT NULL,
    meta_description  TEXT        NOT NULL,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Recherche par slug (page category_show) : index unique.
CREATE UNIQUE INDEX categories_slug_unique ON categories (slug);
-- Chargement des enfants d'une catégorie (relation OneToMany children).
CREATE INDEX categories_parent_id_idx ON categories (parent_id);

CREATE TABLE products (
    id                       UUID        PRIMARY KEY DEFAULT uuidv7(),
    -- ShowContent
    slug                     TEXT        NOT NULL,
    designation              TEXT        NOT NULL,
    short_description        TEXT        NOT NULL,
    long_description         TEXT        NOT NULL,
    meta_title               TEXT        NOT NULL,
    meta_description         TEXT        NOT NULL,
    -- Price (OneToOne dans le modèle) : stocké directement dans la ligne du
    -- produit, comme un Embeddable Doctrine. Aucune jointure pour afficher un
    -- prix, et une seule ligne lue par produit.
    -- Montants en centimes (entiers : jamais de flottants pour de l'argent).
    price_standard           INTEGER     NOT NULL CHECK (price_standard >= 0),
    price_discount           INTEGER     CHECK (price_discount >= 0),
    price_discount_expires_at TIMESTAMPTZ,
    created_at               TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at               TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX products_slug_unique ON products (slug);

-- ManyToMany Product <-> Category.
-- La clé primaire (category_id, product_id) sert la liste des produits d'une
-- catégorie, pagination par curseur comprise :
--   WHERE category_id = $1 AND product_id > $2 ORDER BY product_id
-- est un simple parcours d'index.
CREATE TABLE product_categories (
    category_id UUID NOT NULL REFERENCES categories (id) ON DELETE CASCADE,
    product_id  UUID NOT NULL REFERENCES products (id) ON DELETE CASCADE,
    PRIMARY KEY (category_id, product_id)
);

-- Sens inverse : les catégories d'un produit (page product_show).
CREATE INDEX product_categories_product_id_idx ON product_categories (product_id, category_id);
