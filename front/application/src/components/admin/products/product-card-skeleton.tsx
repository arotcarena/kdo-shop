import { Card, CardContent } from "@/components/admin/ui/card";
import { Skeleton } from "@/components/admin/ui/skeleton";

export function ProductCardSkeleton() {
  return (
    <Card className="h-full gap-0 p-0">
      <CardContent className="flex flex-col gap-2 p-3">
        <Skeleton className="h-4 w-3/4" />
        <Skeleton className="h-3 w-1/2" />
        <Skeleton className="mt-3 h-4 w-16" />
      </CardContent>
    </Card>
  );
}
