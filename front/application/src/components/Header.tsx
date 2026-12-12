import Link from "next/link";

import { getCategoryTree } from "@/lib/catalog";

import { DesktopMenu } from "./menu/DesktopMenu";
import { MobileMenu } from "./menu/MobileMenu";

/**
 * Header (Server Component) : l'arbre des catégories est lu en cache côté
 * serveur et fait partie du HTML statique de chaque page. Seuls les deux
 * menus sont des composants client (interactions).
 */
export async function Header() {
  const tree = await getCategoryTree();

  return (
    <header className="relative border-b border-neutral-200 bg-white">
      <div className="mx-auto flex h-14 max-w-6xl items-center gap-4 px-4">
        <Link href="/" className="font-bold tracking-tight">
          kdo-shop
        </Link>
        {/* Un seul des deux est visible selon la largeur d'écran (CSS, pas de JS) */}
        <MobileMenu tree={tree} />
        <DesktopMenu tree={tree} />
      </div>
    </header>
  );
}
