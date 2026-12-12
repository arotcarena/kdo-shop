import type { FieldValues, Path, UseFormSetError } from "react-hook-form";

import { AdminApiError } from "@/lib/admin/api";

/**
 * Affiche sous chaque champ les erreurs de validation renvoyées par l'API
 * (422). Pour une autre erreur, `fallbackField` reçoit un message générique.
 */
export function setApiErrors<T extends FieldValues>(
  error: unknown,
  setError: UseFormSetError<T>,
  fallbackField: Path<T>,
  fieldMap: Partial<Record<string, Path<T>>> = {},
) {
  if (error instanceof AdminApiError && error.violations.length > 0) {
    for (const violation of error.violations) {
      const field = fieldMap[violation.field] ?? (violation.field as Path<T>);
      setError(field, { message: violation.message });
    }
    return;
  }
  setError(fallbackField, { message: "L'enregistrement a échoué. Veuillez réessayer." });
}
