import {
  Pagination,
  PaginationContent,
  PaginationEllipsis,
  PaginationItem,
  PaginationLink,
  PaginationNext,
  PaginationPrevious,
} from "@/components/admin/ui/pagination";
import { getPaginationRange } from "@/lib/admin/pagination";
import { cn } from "@/lib/admin/utils";

type ResourcePaginationProps = {
  page: number;
  pageCount: number;
  onPageChange: (page: number) => void;
  className?: string;
};

export function ResourcePagination({ page, pageCount, onPageChange, className }: ResourcePaginationProps) {
  return (
    <Pagination className={cn("overflow-x-auto overflow-y-hidden", className)}>
      <PaginationContent className="flex-nowrap">
        <PaginationItem>
          <PaginationPrevious
            href="#"
            text="Précédent"
            onClick={(event) => {
              event.preventDefault();
              if (page > 1) {
                onPageChange(page - 1);
              }
            }}
            aria-disabled={page === 1}
            className={page === 1 ? "pointer-events-none opacity-50" : undefined}
          />
        </PaginationItem>

        {getPaginationRange(page, pageCount).map((item, index) =>
          item === "ellipsis" ? (
            <PaginationItem key={`ellipsis-${index}`}>
              <PaginationEllipsis />
            </PaginationItem>
          ) : (
            <PaginationItem key={item}>
              <PaginationLink
                href="#"
                isActive={item === page}
                onClick={(event) => {
                  event.preventDefault();
                  onPageChange(item);
                }}
              >
                {item}
              </PaginationLink>
            </PaginationItem>
          ),
        )}

        <PaginationItem>
          <PaginationNext
            href="#"
            text="Suivant"
            onClick={(event) => {
              event.preventDefault();
              if (page < pageCount) {
                onPageChange(page + 1);
              }
            }}
            aria-disabled={page === pageCount}
            className={page === pageCount ? "pointer-events-none opacity-50" : undefined}
          />
        </PaginationItem>
      </PaginationContent>
    </Pagination>
  );
}
