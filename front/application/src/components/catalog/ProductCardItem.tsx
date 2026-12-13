import Link from "next/link";

import type { ProductCard } from "@/lib/api/types";
import { productPath } from "@/lib/routes";
import { Card } from "@/ui/Card";

import { PictureImage } from "./PictureImage";
import { PriceTag } from "./PriceTag";

/**
 * Card produit des listings. Sans hook ni état : rendu côté serveur pour la
 * première page (pur HTML, rien à hydrater), réutilisée côté client pour les
 * pages suivantes ("Voir plus").
 *
 * prefetch={true} : quand la card entre dans l'écran, Next précharge la page
 * produit (en cache) → navigation instantanée au clic.
 */
export function ProductCardItem({ product }: { product: ProductCard }) {
  return (
    <li>
      <Link href={productPath(product.slug)} prefetch={true} className="block h-full">
        <Card className="flex h-full flex-col gap-2 hover:border-neutral-400">
          {/* Filtre product_card : 250 × 250 (~10 Ko) au lieu de la photo de 1200 px */}
          <PictureImage
            picture={product.picture}
            filter="product_card"
            width={250}
            height={250}
            fallbackAlt={product.designation}
            className="mx-auto aspect-square w-full max-w-[250px] rounded"
          />
          <h2 className="font-medium">{product.designation}</h2>
          <p className="flex-1 text-sm text-neutral-600">{product.shortDescription}</p>
          <PriceTag price={product.price} />
        </Card>
      </Link>
    </li>
  );
}

/** Grille des cards (mêmes classes pour la 1re page et les suivantes) */
export const productGridClass = "grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4";
