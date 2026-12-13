"use client";

import { EyeIcon, MonitorIcon, PencilIcon, Trash2Icon } from "lucide-react";

import { Button } from "@/components/admin/ui/button";
import { cn } from "@/lib/admin/utils";

type ResourceItemProps = {
  isSelected: boolean;
  isTouching: boolean;
  onSelect: () => void;
  onEdit?: () => void;
  /** Read-only resource: "Voir" button in place of "Modifier" (same spot and color). */
  onShow?: () => void;
  /** "Visualiser" button, first (left with a mouse, top on touch): opens this URL in a new tab. */
  previewHref?: string;
  onDelete?: () => void;
  overlayClassName?: string;
  children: React.ReactNode;
};

export function ResourceItem({
  isSelected,
  isTouching,
  onSelect,
  onEdit,
  onShow,
  previewHref,
  onDelete,
  overlayClassName,
  children,
}: ResourceItemProps) {
  const primaryAction = onEdit
    ? { onClick: onEdit, label: "Modifier", ariaLabel: "Éditer", Icon: PencilIcon }
    : onShow
      ? { onClick: onShow, label: "Voir", ariaLabel: "Voir", Icon: EyeIcon }
      : null;

  const buttonClassName = cn(
    "flex max-h-11 cursor-pointer items-center justify-center gap-2",
    isTouching ? "w-[90%] grow" : "h-10 w-auto flex-1 px-3",
  );

  return (
    <li
      data-resource-item
      onClick={isTouching ? onSelect : undefined}
      className="group relative"
    >
      {children}

      {(previewHref || primaryAction || onDelete) && (
        <div
          className={cn(
            "absolute inset-0 flex rounded-xl bg-background/60 transition-opacity",
            isTouching
              ? cn(
                  // Touch: tapped item, buttons stacked in the middle (large tap targets).
                  "flex-col items-center justify-center gap-1 py-5",
                  isSelected ? "opacity-100" : "pointer-events-none opacity-0",
                )
              : // Mouse: on hover, a row at the bottom — Modifier on the left, Supprimer on the right.
                "flex-row items-end justify-between gap-2 p-3 pointer-events-none opacity-0 group-hover:pointer-events-auto group-hover:opacity-100",
            overlayClassName,
          )}
        >
          {previewHref && (
            <Button
              size="icon"
              variant="light"
              render={<a href={previewHref} target="_blank" rel="noopener" />}
              aria-label="Visualiser (nouvel onglet)"
              onClick={(event) => event.stopPropagation()}
              className={cn(buttonClassName, "bg-sky-700/90 text-white hover:bg-sky-700")}
            >
              <MonitorIcon className="size-4" />
              Visualiser
            </Button>
          )}

          {primaryAction && (
            <Button
              type="button"
              size="icon"
              variant="light"
              aria-label={primaryAction.ariaLabel}
              onClick={(event) => {
                event.stopPropagation();
                primaryAction.onClick();
              }}
              className={cn(buttonClassName, "bg-teal-600/90 text-white hover:bg-teal-600")}
            >
              <primaryAction.Icon className="size-4" />
              {primaryAction.label}
            </Button>
          )}

          {onDelete && (
            <Button
              type="button"
              size="icon"
              variant="default"
              aria-label="Supprimer"
              onClick={(event) => {
                event.stopPropagation();
                onDelete();
              }}
              className={buttonClassName}
            >
              <Trash2Icon className="size-4" />
              Supprimer
            </Button>
          )}
        </div>
      )}
    </li>
  );
}
