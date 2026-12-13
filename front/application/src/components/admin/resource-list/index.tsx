"use client";

import { useEffect, useState } from "react";
import { SearchIcon } from "lucide-react";

import { ConfirmationDialog } from "@/components/admin/common/confirmation-dialog";
import { AdminApiError } from "@/lib/admin/api";
import { Input } from "@/components/admin/ui/input";
import { useDebouncedSearch } from "@/lib/admin/hooks/use-debounced-search";
import { useIsTouching } from "@/lib/admin/hooks/use-is-touching";
import { cn } from "@/lib/admin/utils";
import { ResourceItem } from "./resource-item";
import { ResourcePagination } from "./resource-pagination";

const DEFAULT_SKELETON_COUNT = 3;

const DEFAULT_GRID_CLASS_NAME = "grid-cols-2 gap-4 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6";

type DeleteConfirmationMessage<T> = {
  renderTitle: (item: T) => React.ReactNode;
  renderDescription: (item: T) => React.ReactNode;
};

type ResourceListProps<T> = {
  items: T[];
  /** Server-side total; defaults to items.length (non-paginated list). */
  totalItems?: number;
  page?: number;
  /** Also the number of skeletons while loading; omitted with onPageChange for a non-paginated list. */
  pageSize?: number;
  isLoading?: boolean;
  /**
   * Une autre page (ou recherche) est en cours de chargement, la précédente
   * est encore affichée : la grille s'estompe en attendant.
   */
  isRefreshing?: boolean;
  /** Omitted: no search input nor results count (short, non-searchable list). */
  onSearchChange?: (search: string) => void;
  /** Omitted: no pagination. */
  onPageChange?: (page: number) => void;
  renderItem: (item: T) => React.ReactNode;
  renderItemSkeleton: () => React.ReactNode;
  getItemKey: (item: T) => string | number;
  onEdit?: (item: T) => void;
  /** Read-only resource (e.g. contacts): "Voir" button, ignored if onEdit is set. */
  onShow?: (item: T) => void;
  /** URL opened in a new tab by a "Visualiser" button (e.g. the public rendering). */
  getPreviewHref?: (item: T) => string;
  onDelete?: (item: T) => Promise<void>;
  deleteConfirmationMessage?: DeleteConfirmationMessage<T>;
  searchPlaceholder?: string;
  /** Overrides the default responsive column count (e.g. to size items up on a specific listing). */
  gridClassName?: string;
  /** Extra classes for the item action overlay (e.g. "bottom-12" to leave a card footer usable). */
  overlayClassName?: string;
  /** Extra classes for the search input (e.g. a different focus ring color on the public site). */
  searchInputClassName?: string;
};

export function ResourceList<T>({
  items,
  totalItems = items.length,
  page = 1,
  pageSize = DEFAULT_SKELETON_COUNT,
  isLoading = false,
  isRefreshing = false,
  onSearchChange,
  onPageChange,
  renderItem,
  renderItemSkeleton,
  getItemKey,
  onEdit,
  onShow,
  getPreviewHref,
  onDelete,
  deleteConfirmationMessage = {
    renderTitle: () => "Supprimer cet élément ?",
    renderDescription: () => "Cette action est irréversible.",
  },
  searchPlaceholder = "Rechercher...",
  gridClassName = DEFAULT_GRID_CLASS_NAME,
  overlayClassName,
  searchInputClassName,
}: ResourceListProps<T>) {
  const { inputValue, setInputValue, committedValue } = useDebouncedSearch();
  const isTouching = useIsTouching();

  const [selectedKey, setSelectedKey] = useState<string | number | null>(null);
  const [pendingDelete, setPendingDelete] = useState<T | null>(null);
  const [isDeleting, setIsDeleting] = useState(false);
  const [deleteError, setDeleteError] = useState<string | null>(null);

  useEffect(() => {
    onSearchChange?.(committedValue);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [committedValue]);

  useEffect(() => {
    if (!isTouching || selectedKey === null) {
      return;
    }

    const handleClickOutside = (event: MouseEvent) => {
      const target = event.target as HTMLElement;
      if (!target.closest("[data-resource-item]")) {
        setSelectedKey(null);
      }
    };

    document.addEventListener("click", handleClickOutside);
    return () => document.removeEventListener("click", handleClickOutside);
  }, [isTouching, selectedKey]);

  async function handleConfirmDelete() {
    if (!pendingDelete || !onDelete) {
      return;
    }

    setIsDeleting(true);
    setDeleteError(null);

    try {
      await onDelete(pendingDelete);
      setPendingDelete(null);
      setSelectedKey(null);
    } catch (error) {
      // 409 : l'API explique pourquoi la suppression est impossible
      setDeleteError(
        error instanceof AdminApiError && error.status === 409
          ? error.message
          : "La suppression a échoué. Veuillez réessayer.",
      );
    } finally {
      setIsDeleting(false);
    }
  }

  const pageCount = onPageChange ? Math.max(1, Math.ceil(totalItems / pageSize)) : 1;
  const firstItemIndex = totalItems === 0 ? 0 : (page - 1) * pageSize + 1;
  const lastItemIndex = Math.min(page * pageSize, totalItems);

  function handlePageChange(newPage: number) {
    onPageChange?.(newPage);
    window.scrollTo({ top: 0, behavior: "smooth" });
  }

  return (
    <div className="flex flex-col gap-4 xl:gap-6">
      {onSearchChange && (
        <>
          <div className="relative">
            <SearchIcon className="pointer-events-none absolute left-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" />
            <Input
              type="search"
              value={inputValue}
              onChange={(event) => setInputValue(event.target.value)}
              placeholder={searchPlaceholder}
              className={cn("pl-8 max-w-148", searchInputClassName)}
            />
          </div>

          <p className="text-sm text-muted-foreground">
            {totalItems === 0
              ? "Aucun résultat"
              : `Résultats ${firstItemIndex} à ${lastItemIndex} sur ${totalItems}`}
          </p>
        </>
      )}

      {isLoading ? (
        <ul className={cn("grid", gridClassName)}>
          {Array.from({ length: pageSize }, (_, index) => (
            <li key={index}>{renderItemSkeleton()}</li>
          ))}
        </ul>
      ) : items.length !== 0 && (
        <ul
          aria-busy={isRefreshing}
          className={cn(
            "grid transition-opacity",
            // Délai avant d'estomper : une réponse rapide (cas courant) ne provoque aucun clignotement
            isRefreshing ? "pointer-events-none opacity-50 delay-150 duration-200" : "duration-0",
            gridClassName,
          )}
        >
          {items.map((item) => {
            const key = getItemKey(item);

            return (
              <ResourceItem
                key={key}
                isSelected={selectedKey === key}
                isTouching={isTouching}
                onSelect={() => setSelectedKey((current) => (current === key ? null : key))}
                onEdit={
                  onEdit
                    ? () => {
                        onEdit(item);
                        setSelectedKey(null);
                      }
                    : undefined
                }
                onShow={
                  onShow
                    ? () => {
                        onShow(item);
                        setSelectedKey(null);
                      }
                    : undefined
                }
                previewHref={getPreviewHref?.(item)}
                overlayClassName={overlayClassName}
                onDelete={onDelete ? () => setPendingDelete(item) : undefined}
              >
                {renderItem(item)}
              </ResourceItem>
            );
          })}
        </ul>
      )}

      {pageCount > 1 && (
        <ResourcePagination
          page={page}
          pageCount={pageCount}
          onPageChange={handlePageChange}
          className="my-5"
        />
      )}

      <ConfirmationDialog
        open={pendingDelete !== null}
        onOpenChange={(open) => {
          if (!open) {
            setPendingDelete(null);
            setDeleteError(null);
            setSelectedKey(null);
          }
        }}
        title={pendingDelete ? deleteConfirmationMessage.renderTitle(pendingDelete) : ""}
        description={pendingDelete ? deleteConfirmationMessage.renderDescription(pendingDelete) : ""}
        onConfirm={handleConfirmDelete}
        isConfirming={isDeleting}
        error={deleteError}
      />
    </div>
  );
}
