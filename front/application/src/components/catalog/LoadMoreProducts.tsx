"use client";

import { useInfiniteQuery } from "@tanstack/react-query";
import { useState } from "react";

import { apiClient } from "@/lib/api/client";
import type { Page, ProductCard } from "@/lib/api/types";
import { QueryProvider } from "@/lib/query-client";
import { Button } from "@/ui/Button";

import { ProductCardItem, productGridClass } from "./ProductCardItem";

type LoadMoreProductsProps = {
  categorySlug: string;
  /** nextCursor de la première page, rendue par le serveur */
  cursor: string;
};

/**
 * Pages suivantes des produits d'une catégorie, chargées au clic sur
 * "Voir plus". La première page est rendue par le serveur (HTML statique) :
 * ce composant ne reçoit que le curseur et n'appelle l'API qu'au clic,
 * directement depuis le navigateur.
 */
export function LoadMoreProducts(props: LoadMoreProductsProps) {
  return (
    <QueryProvider>
      <LoadMore {...props} />
    </QueryProvider>
  );
}

function LoadMore({ categorySlug, cursor }: LoadMoreProductsProps) {
  // La requête ne part qu'au premier clic
  const [started, setStarted] = useState(false);

  const { data, fetchNextPage, refetch, hasNextPage, isFetching, isError } = useInfiniteQuery({
    queryKey: ["categoryProducts", categorySlug, cursor],
    queryFn: ({ pageParam, signal }) =>
      apiClient<Page<ProductCard>>(
        `/categories/${encodeURIComponent(categorySlug)}/products?after=${pageParam}`,
        { signal },
      ),
    initialPageParam: cursor,
    getNextPageParam: (lastPage) => lastPage.nextCursor ?? undefined,
    enabled: started,
  });

  const canLoadMore = !started || !data || hasNextPage;

  const loadMore = () => {
    if (!started) setStarted(true);
    // Premier chargement en échec : on le relance
    else if (!data) refetch();
    else fetchNextPage();
  };

  return (
    <>
      {data && (
        <ul className={`mt-4 ${productGridClass}`}>
          {data.pages.map((page) =>
            page.items.map((product) => <ProductCardItem key={product.id} product={product} />),
          )}
        </ul>
      )}
      {isError && <p className="mt-4 text-sm text-red-700">Le chargement a échoué, réessayez.</p>}
      {canLoadMore && (
        <div className="mt-6 flex justify-center">
          <Button disabled={isFetching} onClick={loadMore}>
            {isFetching ? "Chargement…" : "Voir plus"}
          </Button>
        </div>
      )}
    </>
  );
}
