import { useMutation, useQueryClient } from "@tanstack/react-query";

import { adminRequest } from "../../api";
import { revalidateCatalog } from "../../revalidate";
import type { AdminProduct, ProductPatch } from "../../types";
import { adminKeys } from "../query-keys";

/** Le cache du site public est rafraîchi après chaque modification (sans bloquer l'admin) */
const refreshSite = () => {
  revalidateCatalog(["products"]).catch(() => {});
};

export const useCreateProduct = () => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (payload: { designation: string }) =>
      adminRequest<{ id: string }>("/admin/products", { method: "POST", body: payload }),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: adminKeys.products });
      refreshSite();
    },
  });
};

export const useUpdateProduct = () => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, patch }: { id: string; patch: ProductPatch }) =>
      adminRequest<AdminProduct>(`/admin/products/${id}`, { method: "PATCH", body: patch }),
    onSuccess: (product) => {
      // L'API renvoie le produit à jour : pas besoin de le recharger
      queryClient.setQueryData(adminKeys.product(product.id), product);
      queryClient.invalidateQueries({ queryKey: [...adminKeys.products, "list"] });
      refreshSite();
    },
  });
};

export const useDeleteProduct = () => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => adminRequest<void>(`/admin/products/${id}`, { method: "DELETE" }),
    onSuccess: (_, id) => {
      queryClient.removeQueries({ queryKey: adminKeys.product(id) });
      queryClient.invalidateQueries({ queryKey: adminKeys.products });
      refreshSite();
    },
  });
};
