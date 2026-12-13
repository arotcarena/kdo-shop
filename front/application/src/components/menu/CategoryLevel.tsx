import Link from "next/link";

import type { MenuNode } from "@/lib/catalog";
import { categoryPath } from "@/lib/routes";
import { ChevronRightIcon } from "@/ui/icons/ChevronRightIcon";

type CategoryLevelProps = {
  /** Catégories à afficher à ce niveau */
  items: MenuNode[];
  /** Clic sur une catégorie qui a des enfants : on descend d'un niveau */
  onDrill: (node: MenuNode) => void;
  /** Clic sur un lien : on ferme le menu */
  onNavigate: () => void;
  /** Disposition de la liste (verticale dans le drawer, en ligne dans la barre desktop) */
  className?: string;
};

const itemClass =
  "flex w-full items-center justify-between gap-2 rounded-md px-3 py-2 text-left text-sm hover:bg-neutral-100 cursor-pointer";

/**
 * Un niveau du menu, commun au drawer mobile et à la barre desktop :
 * - une catégorie qui a des enfants est un bouton qui affiche ses enfants ;
 * - une catégorie sans enfant est un lien direct vers sa page.
 */
export function CategoryLevel({ items, onDrill, onNavigate, className }: CategoryLevelProps) {
  return (
    <ul className={className}>
      {items.map((node) => (
        <li key={node.slug}>
          {node.children.length > 0 ? (
            <button type="button" className={itemClass} onClick={() => onDrill(node)}>
              {node.designation}
              <ChevronRightIcon size={16} />
            </button>
          ) : (
            <Link href={categoryPath(node.slug)} prefetch={true} className={itemClass} onClick={onNavigate}>
              {node.designation}
            </Link>
          )}
        </li>
      ))}
    </ul>
  );
}

/** Lien "Voir tout" vers la page de la catégorie en cours de navigation */
export function SeeAllLink({ node, onNavigate }: { node: MenuNode; onNavigate: () => void }) {
  return (
    <Link
      href={categoryPath(node.slug)}
      prefetch={true}
      className="block px-3 py-2 text-sm font-semibold underline-offset-4 hover:underline"
      onClick={onNavigate}
    >
      Voir tout « {node.designation} »
    </Link>
  );
}
