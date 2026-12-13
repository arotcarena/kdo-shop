import type { ReactNode, SVGProps } from "react";

export type IconProps = Omit<SVGProps<SVGSVGElement>, "children"> & {
  /** Taille en px (largeur = hauteur). 20 par défaut */
  size?: number;
};

/**
 * Base commune de toutes les icônes : même grille (24×24), même trait
 * (1.75, bouts arrondis), couleur héritée du texte (`currentColor`).
 * Toutes les icônes du projet passent par ici pour rester cohérentes.
 * Décoratives par défaut (aria-hidden) : le libellé est porté par le bouton.
 */
export function Icon({ size = 20, children, ...props }: IconProps & { children: ReactNode }) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.75}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      focusable="false"
      {...props}
    >
      {children}
    </svg>
  );
}
