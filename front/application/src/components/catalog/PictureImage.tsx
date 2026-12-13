import type { Picture } from "@/lib/api/types";
import { type PictureFilter, pictureUrl } from "@/lib/media";

type PictureImageProps = {
  picture: Picture | null;
  /** Filtre de l'API (ex. "product_card" : 250 × 250) ; absent = la photo enregistrée */
  filter?: PictureFilter;
  /** Dimensions réelles du fichier : réservent la place (aucun décalage de mise en page) */
  width: number;
  height: number;
  /** Texte alternatif si la photo n'en a pas (la désignation) */
  fallbackAlt: string;
  /** Image principale de la page : chargée tout de suite, en priorité */
  priority?: boolean;
  className?: string;
};

/**
 * Photo du catalogue. Un simple <img> : le fichier est déjà au bon format,
 * en WebP et sous 100 Ko (l'optimiseur de next/image referait ce travail pour
 * rien). Sans photo : un fond neutre, rien à télécharger.
 */
export function PictureImage({ picture, filter, width, height, fallbackAlt, priority, className }: PictureImageProps) {
  if (!picture) {
    return <div aria-hidden className={`bg-neutral-100 ${className ?? ""}`} style={{ aspectRatio: `${width} / ${height}` }} />;
  }
  return (
    // eslint-disable-next-line @next/next/no-img-element -- déjà optimisée par l'API
    <img
      src={pictureUrl(picture.file, filter)}
      alt={picture.alt || fallbackAlt}
      width={width}
      height={height}
      loading={priority ? "eager" : "lazy"}
      fetchPriority={priority ? "high" : undefined}
      decoding="async"
      className={`bg-neutral-100 object-cover ${className ?? ""}`}
    />
  );
}
