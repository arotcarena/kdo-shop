import { AdminApiError } from "@/lib/admin/api";

/** Formats acceptés par l'API (vérifiés aussi côté API, sur le contenu du fichier) */
export const ACCEPTED_PICTURE_TYPES = "image/jpeg,image/png,image/webp";

/** Message à afficher après l'échec d'un envoi : celui de l'API (422) s'il y en a un */
export function pictureUploadError(error: unknown): string {
  if (error instanceof AdminApiError && error.status === 422) {
    return error.violations[0]?.message ?? error.message;
  }
  return "L'envoi de l'image a échoué. Veuillez réessayer.";
}
