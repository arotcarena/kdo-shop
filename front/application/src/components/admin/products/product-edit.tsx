"use client";

import { ExternalLinkIcon } from "lucide-react";

import { PageBreadcrumb } from "@/components/admin/common/page-breadcrumb";
import { PageTitle } from "@/components/admin/common/page-title";
import { ReturnButton } from "@/components/admin/common/return-button";
import { AdminButton } from "@/components/admin/ui/admin-button";
import { Skeleton } from "@/components/admin/ui/skeleton";
import { useGetProduct } from "@/lib/admin/requests/queries/products";
import { productPath } from "@/lib/routes";

import { ProductForm } from "./product-form";
import { FormSkeleton } from "@/components/admin/common/form-skeleton";

export function ProductEdit({ id }: { id: string }) {
  const { data: product, isLoading, isError } = useGetProduct(id);

  return (
    <div className="flex flex-col gap-4">
      <PageBreadcrumb
        items={[
          { label: "Tableau de bord", href: "/kfp-admin" },
          { label: "Produits", href: "/kfp-admin/produits" },
          { label: product?.designation ?? "..." },
        ]}
        isAdminBreadcrumb
      />

      <div className="flex flex-wrap items-center justify-between gap-4">
        {isLoading ? <Skeleton className="h-6 w-64" /> : <PageTitle>{product?.designation}</PageTitle>}
        {product && (
          <AdminButton
            variant="outline"
            className="gap-2"
            render={<a href={productPath(product.slug)} target="_blank" rel="noopener" />}
          >
            <ExternalLinkIcon className="size-4" />
            Voir sur le site
            <span className="sr-only"> (nouvel onglet)</span>
          </AdminButton>
        )}
      </div>

      {isError ? (
        <p className="text-sm text-destructive">Ce produit est introuvable.</p>
      ) : product ? (
        <ProductForm product={product} />
      ) : (
        <FormSkeleton />
      )}

      <ReturnButton target="/kfp-admin/produits">Retour aux produits</ReturnButton>
    </div>
  );
}
