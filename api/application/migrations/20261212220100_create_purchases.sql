-- Commandes et lignes de commande.
--
-- Une commande est un instantané : adresses, mode de livraison et lignes sont
-- copiés au moment de l'achat et ne bougent plus, même si le produit ou la
-- configuration changent ensuite.
--
-- Address et ShippingMethod (OneToOne dans le modèle) sont stockés directement
-- dans la ligne de la commande, comme des Embeddables Doctrine : lire une
-- commande complète ne demande aucune jointure, sauf pour les lignes.

CREATE TABLE purchases (
    id                       UUID        PRIMARY KEY DEFAULT uuidv7(),
    first_name               TEXT        NOT NULL,
    last_name                TEXT        NOT NULL,
    email                    TEXT        NOT NULL,
    phone                    TEXT        NOT NULL,
    -- Adresse de livraison (Address)
    shipping_first_line      TEXT        NOT NULL,
    shipping_second_line     TEXT,
    shipping_postal_code     TEXT        NOT NULL CHECK (char_length(shipping_postal_code) = 5),
    shipping_city            TEXT        NOT NULL,
    -- Adresse de facturation (Address)
    billing_first_line       TEXT        NOT NULL,
    billing_second_line      TEXT,
    billing_postal_code      TEXT        NOT NULL CHECK (char_length(billing_postal_code) = 5),
    billing_city             TEXT        NOT NULL,
    -- Mode de livraison choisi (ShippingMethod) : nom de la méthode issue de la
    -- configuration en dur, et prix calculé au checkout (en centimes)
    shipping_method_name     TEXT        NOT NULL,
    shipping_method_price    INTEGER     NOT NULL CHECK (shipping_method_price >= 0),
    -- Cycle de vie de la commande
    paid_at                  TIMESTAMPTZ,
    sent_at                  TIMESTAMPTZ,
    delivered_at             TIMESTAMPTZ,
    cancelled_at             TIMESTAMPTZ,
    created_at               TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at               TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Retrouver les commandes d'un client par email (insensible à la casse)
CREATE INDEX purchases_email_idx ON purchases (lower(email));

CREATE TABLE purchase_lines (
    id                  UUID    PRIMARY KEY DEFAULT uuidv7(),
    purchase_id         UUID    NOT NULL REFERENCES purchases (id) ON DELETE CASCADE,
    -- Copie de la désignation et du prix au moment de l'achat
    product_designation TEXT    NOT NULL,
    unit_price          INTEGER NOT NULL CHECK (unit_price >= 0),
    quantity            INTEGER NOT NULL CHECK (quantity > 0)
);

-- Charger les lignes d'une commande (ou de plusieurs : WHERE purchase_id = ANY($1))
CREATE INDEX purchase_lines_purchase_id_idx ON purchase_lines (purchase_id);
