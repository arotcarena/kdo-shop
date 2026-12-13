/** Types des réponses des routes /admin/* de l'API */

import type { Price, ShowContent } from "@/lib/api/types";

/** Page numérotée : éléments + total toutes pages confondues */
export type NumberedPage<T> = {
  items: T[];
  totalItems: number;
};

export type ListParams = {
  page: number;
  itemsPerPage: number;
  search: string;
};

export type AdminProductListItem = {
  id: string;
  slug: string;
  designation: string;
  /** Prix brut : remise telle qu'enregistrée, même expirée */
  price: Price;
  updatedAt: string;
};

export type AdminProduct = ShowContent & {
  id: string;
  price: Price;
  /** Catégories choisies (liens directs, sans les ancêtres hérités) */
  categoryIds: string[];
};

/** PATCH /admin/products/{id} : uniquement les champs modifiés */
export type ProductPatch = Partial<{
  slug: string;
  designation: string;
  shortDescription: string;
  longDescription: string;
  metaTitle: string;
  metaDescription: string;
  priceStandard: number;
  priceDiscount: number | null;
  priceDiscountExpiresAt: string | null;
  categoryIds: string[];
}>;

export type AdminCategoryListItem = {
  id: string;
  slug: string;
  designation: string;
  parentDesignation: string | null;
  updatedAt: string;
};

export type AdminCategory = ShowContent & {
  id: string;
  parentId: string | null;
};

export type CategoryPatch = Partial<{
  slug: string;
  designation: string;
  shortDescription: string;
  longDescription: string;
  metaTitle: string;
  metaDescription: string;
  parentId: string | null;
}>;

/** Catégorie dans les listes de choix (parent, catégories d'un produit) */
export type CategoryOption = {
  id: string;
  parentId: string | null;
  designation: string;
  /** "Maison › Décoration › Bougies" */
  path: string;
  /** 0 pour une racine */
  depth: number;
};
