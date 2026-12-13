import type { ListParams } from "../types";

/** Clés TanStack Query de l'admin, centralisées pour les invalidations */
export const adminKeys = {
  products: ["admin", "products"] as const,
  productList: (params: ListParams) => ["admin", "products", "list", params] as const,
  product: (id: string) => ["admin", "products", "detail", id] as const,
  categories: ["admin", "categories"] as const,
  categoryList: (params: ListParams) => ["admin", "categories", "list", params] as const,
  category: (id: string) => ["admin", "categories", "detail", id] as const,
  categoryOptions: ["admin", "categories", "options"] as const,
};

export function listQueryString({ page, itemsPerPage, search }: ListParams): string {
  const params = new URLSearchParams({ page: String(page), itemsPerPage: String(itemsPerPage) });
  if (search) params.set("search", search);
  return params.toString();
}
