import { Card, CardContent } from "@/components/admin/ui/card";
import type { AdminCategoryListItem } from "@/lib/admin/types";

export function CategoryCard({ category }: { category: AdminCategoryListItem }) {
  return (
    <Card className="h-full gap-0 p-0">
      <CardContent className="flex h-full flex-col gap-1 p-3">
        <p className="text-sm font-medium">{category.designation}</p>
        <p className="truncate text-xs text-muted-foreground">{category.slug}</p>
        <p className="mt-auto pt-2 text-xs text-muted-foreground">
          {category.parentDesignation ? <>Dans « {category.parentDesignation} »</> : <span className="italic">Catégorie racine</span>}
        </p>
      </CardContent>
    </Card>
  );
}
