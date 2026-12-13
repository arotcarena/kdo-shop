import { API_URL } from "./api/client";

/**
 * URLs des photos. Elles sont servies par l'API (ou nginx / un CDN devant
 * elle) et chargées directement par le navigateur, sans passer par Next.
 */
const MEDIA_URL = `${API_URL}/media`;

/**
 * Filtres de l'API (≈ LiipImagine), déclarés dans
 * api/application/src/pictures/presets.rs.
 */
export const PICTURE_FILTERS = {
  /** Photo d'un produit sur sa card : 250 × 250 au lieu de 1200 × 1200 */
  product_card: { width: 250, height: 250 },
} as const;

export type PictureFilter = keyof typeof PICTURE_FILTERS;

/** URL d'une photo telle qu'enregistrée, ou passée par un filtre */
export function pictureUrl(file: string, filter?: PictureFilter): string {
  return filter ? `${MEDIA_URL}/cache/${filter}/${file}` : `${MEDIA_URL}/pictures/${file}`;
}
