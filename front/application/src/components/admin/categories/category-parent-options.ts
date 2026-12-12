import type { FormFieldOption } from "@/components/admin/common/form-field";
import type { CategoryOption } from "@/lib/admin/types";

import { ROOT_VALUE } from "./category-schema";

/**
 * Choix possibles pour le parent d'une catégorie : « aucun » (racine) puis
 * toutes les catégories avec leur chemin, SAUF la catégorie elle-même et ses
 * descendantes (on ne range pas une catégorie dans sa propre branche).
 */
export function parentOptions(options: CategoryOption[], excludedId?: string): FormFieldOption[] {
  const excluded = new Set<string>();
  if (excludedId) {
    excluded.add(excludedId);
    // Les options sont dans l'ordre de l'arbre : un parent avant ses enfants
    for (const option of options) {
      if (option.parentId && excluded.has(option.parentId)) excluded.add(option.id);
    }
  }
  return [
    { value: ROOT_VALUE, label: "Aucune (catégorie racine)" },
    ...options.filter((option) => !excluded.has(option.id)).map((option) => ({ value: option.id, label: option.path })),
  ];
}
