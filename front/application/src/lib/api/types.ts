/**
 * Types des réponses de l'API (JSON en camelCase).
 * Montants en centimes, dates en ISO 8601 (UTC).
 */

/** Page de résultats paginée par curseur */
export type Page<T> = {
  items: T[];
  /** À passer en `?after=` pour la page suivante ; null s'il n'y en a plus */
  nextCursor: string | null;
};

/** Champs communs aux entités affichables (ShowContentTrait) */
export type ShowContent = {
  slug: string;
  designation: string;
  shortDescription: string;
  longDescription: string;
  metaTitle: string;
  metaDescription: string;
  createdAt: string;
  updatedAt: string;
};

/** GET /categories : une entrée à plat */
export type CategoryMenuItem = {
  id: string;
  parentId: string | null;
  slug: string;
  designation: string;
};

export type CategoryLink = {
  slug: string;
  designation: string;
};

/** GET /categories/{slug} */
export type Category = ShowContent & {
  id: string;
  parent: CategoryLink | null;
  children: CategoryLink[];
};

export type Price = {
  standard: number;
  /** Prix remisé, null s'il n'y a pas de remise ou si elle a expiré */
  discount: number | null;
  discountExpiresAt: string | null;
};

/** GET /categories/{slug}/products */
export type ProductCard = {
  id: string;
  slug: string;
  designation: string;
  shortDescription: string;
  price: Price;
};

/** GET /products/{slug} */
export type Product = ShowContent & {
  id: string;
  price: Price;
  categories: CategoryLink[];
};
