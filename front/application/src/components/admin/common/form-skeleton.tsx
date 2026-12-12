import { Skeleton } from "@/components/admin/ui/skeleton";

/** Squelette des formulaires d'édition, en attendant les données */
export function FormSkeleton() {
  return (
    <div className="flex max-w-xl flex-col gap-6 xl:max-w-[1400px] xl:flex-row xl:gap-12">
      {[0, 1].map((column) => (
        <div key={column} className="flex flex-col gap-6 xl:w-1/2">
          {Array.from({ length: 4 }, (_, index) => (
            <div key={index} className="flex flex-col gap-2">
              <Skeleton className="h-4 w-24" />
              <Skeleton className="h-10 w-full" />
            </div>
          ))}
        </div>
      ))}
    </div>
  );
}
