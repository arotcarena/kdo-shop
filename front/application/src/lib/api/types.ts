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

/**
 * Photo : `file` sert à construire l'URL (voir lib/media.ts).
 * `alt` peut être vide : afficher alors la désignation.
 */
export type Picture = {
  file: string;
  alt: string;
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

/** Sous-catégorie sur la page d'une catégorie, affichée en card */
export type CategoryCard = CategoryLink & {
  smallPicture: Picture | null;
};

/** GET /categories/{slug} */
export type Category = ShowContent & {
  id: string;
  parent: CategoryLink | null;
  children: CategoryCard[];
  /** 250 × 250, pour la card de la catégorie */
  smallPicture: Picture | null;
  /** 1200 × 675, en haut de la page catégorie */
  largePicture: Picture | null;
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
  /** Photo principale (position 1) ; null si le produit n'en a pas */
  picture: Picture | null;
};

/** GET /products/{slug} */
export type Product = ShowContent & {
  id: string;
  price: Price;
  categories: CategoryLink[];
  /** 1200 × 1200, dans l'ordre d'affichage */
  pictures: Picture[];
};
