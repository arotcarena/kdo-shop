import type { Price } from "@/lib/api/types";
import { formatPrice } from "@/lib/format";

/** Prix d'un produit : prix barré + prix remisé si une remise est en cours */
export function PriceTag({ price }: { price: Price }) {
  if (price.discount === null) {
    return <p className="font-semibold">{formatPrice(price.standard)}</p>;
  }
  return (
    <p className="flex items-baseline gap-2">
      <span className="font-semibold text-red-700">{formatPrice(price.discount)}</span>
      <s className="text-sm text-neutral-500">{formatPrice(price.standard)}</s>
    </p>
  );
}
