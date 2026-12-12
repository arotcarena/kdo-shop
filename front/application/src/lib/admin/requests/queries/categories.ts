import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { apiClient } from "@/lib/api/client";
import type { CategoryMenuItem } from "@/lib/api/types";

import { adminRequest } from "../../api";
import type { AdminCategory, AdminCategoryListItem, CategoryOption, ListParams, NumberedPage } from "../../types";
import { adminKeys, listQueryString } from "../query-keys";

export const useGetCategories = (params: ListParams) =>
  useQuery({
    queryKey: adminKeys.categoryList(params),
    queryFn: ({ signal }) =>
      adminRequest<NumberedPage<AdminCategoryListItem>>(`/admin/categories?${listQueryString(params)}`, { signal }),
    placeholderData: keepPreviousData,
  });

export const useGetCategory = (id: string) =>
  useQuery({
    queryKey: adminKeys.category(id),
    queryFn: ({ signal }) => adminRequest<AdminCategory>(`/admin/categories/${id}`, { signal }),
  });

/**
 * Toutes les catégories, triées comme l'arbre (chaque catégorie suivie de ses
 * enfants), avec leur chemin complet : pour les listes de choix.
 * Lit la route publique GET /categories (l'arbre complet à plat).
 */
export const useGetCategoryOptions = () =>
  useQuery({
    queryKey: adminKeys.categoryOptions,
    queryFn: async ({ signal }) => toOptions(await apiClient<CategoryMenuItem[]>("/categories", { signal })),
  });

function toOptions(items: CategoryMenuItem[]): CategoryOption[] {
  const childrenOf = new Map<string | null, CategoryMenuItem[]>();
  for (const item of items) {
    const siblings = childrenOf.get(item.parentId) ?? [];
    siblings.push(item);
    childrenOf.set(item.parentId, siblings);
  }
  const options: CategoryOption[] = [];
  const walk = (parentId: string | null, path: string, depth: number) => {
    // L'API trie déjà par désignation
    for (const item of childrenOf.get(parentId) ?? []) {
      const itemPath = path ? `${path} › ${item.designation}` : item.designation;
      options.push({ id: item.id, parentId: item.parentId, designation: item.designation, path: itemPath, depth });
      walk(item.id, itemPath, depth + 1);
    }
  };
  walk(null, "", 0);
  return options;
}
