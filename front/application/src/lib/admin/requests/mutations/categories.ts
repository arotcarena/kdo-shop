import { useMutation, useQueryClient } from "@tanstack/react-query";

import { adminRequest } from "../../api";
import { revalidateCatalog } from "../../revalidate";
import type { AdminCategory, CategoryPatch } from "../../types";
import { adminKeys } from "../query-keys";

/**
 * Une catégorie modifiée touche le menu et les pages catégorie ("categories"),
 * mais aussi les listes de produits et les pages produit ("products").
 */
const refreshSite = () => {
  revalidateCatalog(["categories", "products"]).catch(() => {});
};

export const useCreateCategory = () => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (payload: { designation: string; parentId: string | null }) =>
      adminRequest<{ id: string }>("/admin/categories", { method: "POST", body: payload }),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: adminKeys.categories });
      refreshSite();
    },
  });
};

export const useUpdateCategory = () => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, patch }: { id: string; patch: CategoryPatch }) =>
      adminRequest<AdminCategory>(`/admin/categories/${id}`, { method: "PATCH", body: patch }),
    onSuccess: (category) => {
      queryClient.setQueryData(adminKeys.category(category.id), category);
      queryClient.invalidateQueries({ queryKey: [...adminKeys.categories, "list"] });
      queryClient.invalidateQueries({ queryKey: adminKeys.categoryOptions });
      refreshSite();
    },
  });
};

export const useDeleteCategory = () => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => adminRequest<void>(`/admin/categories/${id}`, { method: "DELETE" }),
    onSuccess: (_, id) => {
      queryClient.removeQueries({ queryKey: adminKeys.category(id) });
      queryClient.invalidateQueries({ queryKey: adminKeys.categories });
      // Les produits liés ont pu changer de catégories
      queryClient.invalidateQueries({ queryKey: adminKeys.products });
      refreshSite();
    },
  });
};
