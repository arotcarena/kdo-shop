"use client";

import { ExternalLinkIcon } from "lucide-react";

import { PageBreadcrumb } from "@/components/admin/common/page-breadcrumb";
import { PageTitle } from "@/components/admin/common/page-title";
import { ReturnButton } from "@/components/admin/common/return-button";
import { FormSkeleton } from "@/components/admin/common/form-skeleton";
import { AdminButton } from "@/components/admin/ui/admin-button";
import { Skeleton } from "@/components/admin/ui/skeleton";
import { useGetCategory } from "@/lib/admin/requests/queries/categories";
import { categoryPath } from "@/lib/routes";

import { CategoryForm } from "./category-form";

export function CategoryEdit({ id }: { id: string }) {
  const { data: category, isLoading, isError } = useGetCategory(id);

  return (
    <div className="flex flex-col gap-4">
      <PageBreadcrumb
        items={[
          { label: "Tableau de bord", href: "/kfp-admin" },
          { label: "Catégories", href: "/kfp-admin/categories" },
          { label: category?.designation ?? "..." },
        ]}
        isAdminBreadcrumb
      />

      <div className="flex flex-wrap items-center justify-between gap-4">
        {isLoading ? <Skeleton className="h-6 w-64" /> : <PageTitle>{category?.designation}</PageTitle>}
        {category && (
          <AdminButton
            variant="outline"
            className="gap-2"
            render={<a href={categoryPath(category.slug)} target="_blank" rel="noopener" />}
          >
            <ExternalLinkIcon className="size-4" />
            Voir sur le site
            <span className="sr-only"> (nouvel onglet)</span>
          </AdminButton>
        )}
      </div>

      {isError ? (
        <p className="text-sm text-destructive">Cette catégorie est introuvable.</p>
      ) : category ? (
        <CategoryForm category={category} />
      ) : (
        <FormSkeleton />
      )}

      <ReturnButton target="/kfp-admin/categories">Retour aux catégories</ReturnButton>
    </div>
  );
}
