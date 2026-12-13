"use client";

import { useState } from "react";

import type { MenuNode } from "@/lib/catalog";
import { Button } from "@/ui/Button";
import { Drawer } from "@/ui/Drawer";
import { ChevronLeftIcon } from "@/ui/icons/ChevronLeftIcon";
import { MenuIcon } from "@/ui/icons/MenuIcon";

import { CategoryLevel, SeeAllLink } from "./CategoryLevel";

/**
 * Menu mobile : bouton burger + drawer.
 * Au départ, le drawer liste les catégories racines. Un clic sur une catégorie
 * qui a des enfants affiche ses enfants (avec "Retour" et "Voir tout"), etc.
 * État local au composant : ouvrir/naviguer dans le menu ne fait re-rendre
 * que ce composant.
 */
export function MobileMenu({ tree }: { tree: MenuNode[] }) {
  const [open, setOpen] = useState(false);
  // Chemin parcouru dans l'arbre (vide = racines)
  const [path, setPath] = useState<MenuNode[]>([]);
  const current = path.at(-1);

  const openMenu = () => {
    setPath([]);
    setOpen(true);
  };
  const close = () => setOpen(false);

  return (
    <div className="order-first md:hidden">
      <Button variant="ghost" iconOnly aria-label="Ouvrir le menu" onClick={openMenu}>
        <MenuIcon />
      </Button>
      <Drawer
        open={open}
        onClose={close}
        title={current?.designation ?? "Catégories"}
        headerStart={
          current && (
            <Button variant="ghost" iconOnly aria-label="Retour" onClick={() => setPath(path.slice(0, -1))}>
              <ChevronLeftIcon />
            </Button>
          )
        }
      >
        <nav aria-label="Catégories" className="p-2">
          {current && <SeeAllLink node={current} onNavigate={close} />}
          <CategoryLevel
            items={current ? current.children : tree}
            onDrill={(node) => setPath([...path, node])}
            onNavigate={close}
          />
        </nav>
      </Drawer>
    </div>
  );
}
