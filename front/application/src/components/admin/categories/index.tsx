"use client";

import { useRouter } from "next/navigation";
import { useState } from "react";

import { PageBreadcrumb } from "@/components/admin/common/page-breadcrumb";
import { PageTitle } from "@/components/admin/common/page-title";
import { ResourceList } from "@/components/admin/resource-list";
import { useDeleteCategory } from "@/lib/admin/requests/mutations/categories";
import { useGetCategories } from "@/lib/admin/requests/queries/categories";
import { categoryPath } from "@/lib/routes";

import { CategoryAddControl } from "./category-add-control";
import { CategoryCard } from "./category-card";
import { CategoryCardSkeleton } from "./category-card-skeleton";

const ITEMS_PER_PAGE = 24;

export function Categories() {
  const router = useRouter();
  const [page, setPage] = useState(1);
  const [search, setSearch] = useState("");

  const { data, isLoading, isPlaceholderData } = useGetCategories({ page, itemsPerPage: ITEMS_PER_PAGE, search });
  const deleteCategory = useDeleteCategory();

  return (
    <div className="flex flex-col gap-4 pb-10">
      <PageBreadcrumb items={[{ label: "Tableau de bord", href: "/kfp-admin" }, { label: "Catégories" }]} isAdminBreadcrumb />

      <PageTitle>Catégories</PageTitle>

      <ResourceList
        items={data?.items ?? []}
        totalItems={data?.totalItems ?? 0}
        page={page}
        pageSize={ITEMS_PER_PAGE}
        isLoading={isLoading}
        isRefreshing={isPlaceholderData}
        searchPlaceholder="Rechercher une catégorie..."
        onSearchChange={(value) => {
          setSearch(value);
          setPage(1);
        }}
        onPageChange={setPage}
        renderItem={(category) => <CategoryCard category={category} />}
        renderItemSkeleton={() => <CategoryCardSkeleton />}
        getItemKey={(category) => category.id}
        getPreviewHref={(category) => categoryPath(category.slug)}
        onEdit={(category) => router.push(`/kfp-admin/categories/${category.id}`)}
        onDelete={async (category) => {
          // Sous-catégories présentes : l'API répond 409, son message s'affiche dans la fenêtre
          await deleteCategory.mutateAsync(category.id);
          if (data && data.items.length === 1 && page > 1) {
            setPage(page - 1);
          }
        }}
        deleteConfirmationMessage={{
          renderTitle: (category) => (
            <>
              Supprimer <span className="text-destructive">{category.designation}</span> ?
            </>
          ),
          renderDescription: () =>
            "Les produits de cette catégorie ne seront pas supprimés, mais n'y seront plus rangés. Une catégorie qui a des sous-catégories ne peut pas être supprimée.",
        }}
        gridClassName="grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4"
      />

      <CategoryAddControl />
    </div>
  );
}
