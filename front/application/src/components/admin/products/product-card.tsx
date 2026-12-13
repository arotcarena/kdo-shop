import { Card, CardContent } from "@/components/admin/ui/card";
import type { AdminProductListItem } from "@/lib/admin/types";
import { formatPrice } from "@/lib/format";

export function ProductCard({ product }: { product: AdminProductListItem }) {
  const { standard, discount, discountExpiresAt } = product.price;
  const discountExpired = discountExpiresAt !== null && new Date(discountExpiresAt) < new Date();

  return (
    <Card className="h-full gap-0 p-0">
      <CardContent className="flex h-full flex-col gap-1 p-3">
        <p className="line-clamp-2 text-sm font-medium">{product.designation}</p>
        <p className="truncate text-xs text-muted-foreground">{product.slug}</p>
        <p className="mt-auto flex flex-wrap items-baseline gap-x-2 pt-2 text-sm">
          {discount === null ? (
            <span>{formatPrice(standard)}</span>
          ) : (
            <>
              <span className={discountExpired ? "text-muted-foreground" : "font-medium text-red-700"}>
                {formatPrice(discount)}
              </span>
              <s className="text-muted-foreground">{formatPrice(standard)}</s>
              {discountExpired && <span className="text-xs italic text-muted-foreground">remise expirée</span>}
            </>
          )}
        </p>
      </CardContent>
    </Card>
  );
}
