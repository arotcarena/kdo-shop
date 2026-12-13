"use client";

import { useRouter } from "next/navigation";
import { useState } from "react";

import { PageBreadcrumb } from "@/components/admin/common/page-breadcrumb";
import { PageTitle } from "@/components/admin/common/page-title";
import { ResourceList } from "@/components/admin/resource-list";
import { useDeleteProduct } from "@/lib/admin/requests/mutations/products";
import { useGetProducts } from "@/lib/admin/requests/queries/products";
import { productPath } from "@/lib/routes";

import { ProductAddControl } from "./product-add-control";
import { ProductCard } from "./product-card";
import { ProductCardSkeleton } from "./product-card-skeleton";

const ITEMS_PER_PAGE = 24;

// Même page que cbdsiv : recherche, grille de cards, pagination, ajout en bas
export function Products() {
  const router = useRouter();
  const [page, setPage] = useState(1);
  const [search, setSearch] = useState("");

  const { data, isLoading, isPlaceholderData } = useGetProducts({ page, itemsPerPage: ITEMS_PER_PAGE, search });
  const deleteProduct = useDeleteProduct();

  return (
    <div className="flex flex-col gap-4 pb-10">
      <PageBreadcrumb items={[{ label: "Tableau de bord", href: "/kfp-admin" }, { label: "Produits" }]} isAdminBreadcrumb />

      <PageTitle>Produits</PageTitle>

      <ResourceList
        items={data?.items ?? []}
        totalItems={data?.totalItems ?? 0}
        page={page}
        pageSize={ITEMS_PER_PAGE}
        isLoading={isLoading}
        isRefreshing={isPlaceholderData}
        searchPlaceholder="Rechercher un produit..."
        onSearchChange={(value) => {
          setSearch(value);
          setPage(1);
        }}
        onPageChange={setPage}
        renderItem={(product) => <ProductCard product={product} />}
        renderItemSkeleton={() => <ProductCardSkeleton />}
        getItemKey={(product) => product.id}
        getPreviewHref={(product) => productPath(product.slug)}
        onEdit={(product) => router.push(`/kfp-admin/produits/${product.id}`)}
        onDelete={async (product) => {
          await deleteProduct.mutateAsync(product.id);
          // Dernier élément de la dernière page supprimé : on recule d'une page
          if (data && data.items.length === 1 && page > 1) {
            setPage(page - 1);
          }
        }}
        deleteConfirmationMessage={{
          renderTitle: (product) => (
            <>
              Supprimer <span className="text-destructive">{product.designation}</span> ?
            </>
          ),
          renderDescription: () => "Cette action est irréversible.",
        }}
        gridClassName="grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4"
      />

      <ProductAddControl />
    </div>
  );
}
