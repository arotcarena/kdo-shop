"use client";

import { useState } from "react";

import { Checkbox } from "@/components/admin/ui/checkbox";
import { Label } from "@/components/admin/ui/label";
import { Skeleton } from "@/components/admin/ui/skeleton";
import { useUpdateProduct } from "@/lib/admin/requests/mutations/products";
import { useGetCategoryOptions } from "@/lib/admin/requests/queries/categories";
import type { AdminProduct } from "@/lib/admin/types";

/**
 * Catégories du produit : l'arbre complet en cases à cocher (indentées par
 * niveau). Chaque clic enregistre tout de suite, comme les autres champs.
 * On ne coche que les catégories précises : le produit apparaît
 * automatiquement dans leurs catégories parentes.
 */
export function ProductCategoriesField({ product }: { product: AdminProduct }) {
  const { data: options, isLoading } = useGetCategoryOptions();
  const updateProduct = useUpdateProduct();
  const [error, setError] = useState<string | null>(null);

  const toggle = (categoryId: string, checked: boolean) => {
    const categoryIds = checked
      ? [...product.categoryIds, categoryId]
      : product.categoryIds.filter((id) => id !== categoryId);
    setError(null);
    updateProduct.mutate(
      { id: product.id, patch: { categoryIds } },
      { onError: () => setError("L'enregistrement a échoué. Veuillez réessayer.") },
    );
  };

  return (
    <fieldset className="flex flex-col gap-2">
      <legend className="mb-2 text-sm font-medium">Catégories</legend>
      <p className="text-xs text-muted-foreground">
        Cochez les catégories les plus précises : le produit apparaît aussi dans leurs catégories parentes.
      </p>

      {isLoading ? (
        <div className="flex flex-col gap-2">
          {Array.from({ length: 6 }, (_, index) => (
            <Skeleton key={index} className="h-5 w-48" />
          ))}
        </div>
      ) : (
        <ul className="max-h-96 overflow-y-auto rounded-lg border p-3">
          {options?.map((option) => {
            const id = `category-${option.id}`;
            return (
              <li key={option.id} className="flex items-center gap-2 py-1" style={{ paddingLeft: option.depth * 20 }}>
                <Checkbox
                  id={id}
                  checked={product.categoryIds.includes(option.id)}
                  onCheckedChange={(checked) => toggle(option.id, checked === true)}
                  disabled={updateProduct.isPending}
                />
                <Label htmlFor={id} className="cursor-pointer font-normal">
                  {option.designation}
                </Label>
              </li>
            );
          })}
        </ul>
      )}

      {error && <p className="text-sm text-destructive">{error}</p>}
    </fieldset>
  );
}
