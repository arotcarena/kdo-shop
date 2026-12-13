import { useMutation, useQueryClient } from "@tanstack/react-query";

import { adminRequest } from "../../api";
import { revalidateCatalog } from "../../revalidate";
import type { AdminCategory, AdminPicture, AdminProduct, CategoryPictureSlot } from "../../types";
import { adminKeys } from "../query-keys";

/**
 * Photos des produits et des catégories. Le fichier d'origine est envoyé tel
 * quel (multipart) : vérification, redimensionnement, conversion en WebP et
 * compression sont faits par l'API.
 *
 * Après chaque modification, le cache du site public est rafraîchi : une
 * photo de produit apparaît sur les cards et la page produit ("products"),
 * une photo de catégorie sur la page catégorie et ses parentes ("categories").
 */
const refreshSite = (tags: ("products" | "categories")[]) => {
  revalidateCatalog(tags).catch(() => {});
};

/** L'API renvoie le produit à jour : mis directement dans le cache */
const useOnProductUpdated = () => {
  const queryClient = useQueryClient();
  return (product: AdminProduct) => {
    queryClient.setQueryData(adminKeys.product(product.id), product);
    queryClient.invalidateQueries({ queryKey: [...adminKeys.products, "list"] });
    refreshSite(["products"]);
  };
};

export const useAddProductPictures = () => {
  const onUpdated = useOnProductUpdated();
  return useMutation({
    mutationFn: ({ productId, files }: { productId: string; files: File[] }) => {
      const form = new FormData();
      for (const file of files) form.append("files", file);
      return adminRequest<AdminProduct>(`/admin/products/${productId}/pictures`, { method: "POST", body: form });
    },
    onSuccess: onUpdated,
  });
};

export const useReorderProductPictures = () => {
  const onUpdated = useOnProductUpdated();
  return useMutation({
    mutationFn: ({ productId, pictureIds }: { productId: string; pictureIds: string[] }) =>
      adminRequest<AdminProduct>(`/admin/products/${productId}/pictures/order`, {
        method: "PUT",
        body: { pictureIds },
      }),
    onSuccess: onUpdated,
  });
};

export const useDeleteProductPicture = () => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ picture }: { productId: string; picture: AdminPicture }) =>
      adminRequest<void>(`/admin/pictures/${picture.id}`, { method: "DELETE" }),
    onSuccess: (_, { productId, picture }) => {
      // Même calcul que l'API : la photo disparaît, les suivantes remontent d'un rang
      queryClient.setQueryData<AdminProduct>(adminKeys.product(productId), (product) =>
        product
          ? {
              ...product,
              pictures: product.pictures
                .filter((p) => p.id !== picture.id)
                .map((p) => (p.position > picture.position ? { ...p, position: p.position - 1 } : p)),
            }
          : product,
      );
      queryClient.invalidateQueries({ queryKey: [...adminKeys.products, "list"] });
      refreshSite(["products"]);
    },
  });
};

const slotKey = { small: "smallPicture", large: "largePicture" } as const;

export const useSetCategoryPicture = () => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ categoryId, slot, file }: { categoryId: string; slot: CategoryPictureSlot; file: File }) => {
      const form = new FormData();
      form.append("file", file);
      return adminRequest<AdminCategory>(`/admin/categories/${categoryId}/pictures/${slot}`, {
        method: "PUT",
        body: form,
      });
    },
    onSuccess: (category) => {
      queryClient.setQueryData(adminKeys.category(category.id), category);
      refreshSite(["categories"]);
    },
  });
};

export const useDeleteCategoryPicture = () => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ picture }: { categoryId: string; slot: CategoryPictureSlot; picture: AdminPicture }) =>
      adminRequest<void>(`/admin/pictures/${picture.id}`, { method: "DELETE" }),
    onSuccess: (_, { categoryId, slot }) => {
      queryClient.setQueryData<AdminCategory>(adminKeys.category(categoryId), (category) =>
        category ? { ...category, [slotKey[slot]]: null } : category,
      );
      refreshSite(["categories"]);
    },
  });
};
