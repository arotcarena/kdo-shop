"use client";

import Link from "next/link";
import { useState } from "react";

import type { MenuNode } from "@/lib/catalog";
import { categoryPath } from "@/lib/routes";
import { Button } from "@/ui/Button";
import { ChevronLeftIcon } from "@/ui/icons/ChevronLeftIcon";

import { CategoryLevel, SeeAllLink } from "./CategoryLevel";

/**
 * Menu desktop : les catégories racines dans le header.
 * Au survol d'une racine qui a des enfants, une barre s'ouvre sous le header
 * avec ses enfants. Un clic sur un enfant qui a lui-même des enfants les
 * affiche à leur tour dans la barre, etc. La barre se ferme quand la souris
 * quitte le menu ou qu'un lien est cliqué.
 *
 * La barre n'est dans le DOM que lorsqu'elle est ouverte. Le header doit être
 * `relative` : la barre se positionne sous lui.
 */
export function DesktopMenu({ tree }: { tree: MenuNode[] }) {
  // Chemin parcouru dans l'arbre : path[0] est la racine survolée
  const [path, setPath] = useState<MenuNode[]>([]);
  const current = path.at(-1);

  const close = () => setPath([]);
  const openRoot = (root: MenuNode) => setPath(root.children.length > 0 ? [root] : []);

  return (
    <nav aria-label="Catégories" className="hidden h-full md:block" onMouseLeave={close}>
      <ul className="flex h-full items-stretch gap-1">
        {tree.map((root) => (
          <li key={root.slug} className="flex" onMouseEnter={() => openRoot(root)}>
            <Link
              href={categoryPath(root.slug)}
              prefetch={true}
              className={`flex items-center border-b-2 px-3 text-sm font-medium ${
                path[0] === root ? "border-neutral-900" : "border-transparent"
              }`}
              onFocus={() => openRoot(root)}
              onClick={close}
            >
              {root.designation}
            </Link>
          </li>
        ))}
      </ul>

      {current && (
        <div className="absolute inset-x-0 top-full z-10 border-b border-neutral-200 bg-white shadow-sm">
          <div className="mx-auto flex max-w-6xl items-start gap-4 px-4 py-3">
            {path.length > 1 && (
              <Button variant="ghost" onClick={() => setPath(path.slice(0, -1))}>
                <ChevronLeftIcon size={16} />
                Retour
              </Button>
            )}
            <div className="flex-1">
              <SeeAllLink node={current} onNavigate={close} />
              <CategoryLevel
                items={current.children}
                onDrill={(node) => setPath([...path, node])}
                onNavigate={close}
                className="grid grid-cols-4 gap-1"
              />
            </div>
          </div>
        </div>
      )}
    </nav>
  );
}
