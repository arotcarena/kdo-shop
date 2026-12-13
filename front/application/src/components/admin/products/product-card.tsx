import { Card, CardContent } from "@/components/admin/ui/card";
import type { AdminProductListItem } from "@/lib/admin/types";
import { formatPrice } from "@/lib/format";
import { pictureUrl } from "@/lib/media";

export function ProductCard({ product }: { product: AdminProductListItem }) {
  const { standard, discount, discountExpiresAt } = product.price;
  const discountExpired = discountExpiresAt !== null && new Date(discountExpiresAt) < new Date();

  return (
    <Card className="h-full gap-0 p-0">
      <CardContent className="flex h-full gap-3 p-3">
        {product.picture ? (
          // eslint-disable-next-line @next/next/no-img-element -- vignette déjà optimisée par l'API
          <img
            src={pictureUrl(product.picture.file, "product_card")}
            alt=""
            width={250}
            height={250}
            loading="lazy"
            decoding="async"
            className="size-16 shrink-0 rounded-md object-cover"
          />
        ) : (
          <div aria-hidden className="size-16 shrink-0 rounded-md bg-muted" />
        )}
        <div className="flex min-w-0 flex-1 flex-col gap-1">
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
        </div>
      </CardContent>
    </Card>
  );
}
