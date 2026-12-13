-- Table des utilisateurs
CREATE TABLE users (
    -- UUID v7 : identifiant non devinable (on peut l'exposer dans les URLs),
    -- mais ordonné dans le temps → insertions efficaces dans l'index et
    -- pagination par curseur possible directement sur l'id.
    -- uuidv7() est natif depuis PostgreSQL 18.
    id            UUID        PRIMARY KEY DEFAULT uuidv7(),
    email         TEXT        NOT NULL,
    -- Jamais le mot de passe en clair : uniquement son hash (argon2)
    password_hash TEXT        NOT NULL,
    first_name    TEXT        NOT NULL,
    last_name     TEXT        NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Unicité de l'email sans tenir compte de la casse (Foo@x.com = foo@x.com).
-- Cet index sert aussi aux recherches par email (connexion) :
-- il faudra filtrer avec WHERE lower(email) = lower($1).
CREATE UNIQUE INDEX users_email_unique ON users (lower(email));
