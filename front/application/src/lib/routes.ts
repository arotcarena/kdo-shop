/** URLs des pages : un seul endroit à modifier si les routes changent */

export const categoryPath = (slug: string) => `/categorie/${slug}`;

export const productPath = (slug: string) => `/produit/${slug}`;

/**
 * Slug factice renvoyé par generateStaticParams quand aucune donnée n'est
 * disponible au build (Cache Components exige au moins un paramètre).
 * Les pages le traitent avec notFound(), sans appeler l'API.
 */
export const PLACEHOLDER_SLUG = "__placeholder__";
