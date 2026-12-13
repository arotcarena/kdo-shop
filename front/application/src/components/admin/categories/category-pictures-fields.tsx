"use client";

import { PictureField } from "@/components/admin/common/picture-field";
import { useDeleteCategoryPicture, useSetCategoryPicture } from "@/lib/admin/requests/mutations/pictures";
import type { AdminCategory, CategoryPictureSlot } from "@/lib/admin/types";

const SLOTS = [
  {
    slot: "small",
    label: "Petite photo",
    description: "Sur la card de la catégorie. Recadrée en 250 × 250.",
    width: 250,
    height: 250,
    className: "max-w-60",
  },
  {
    slot: "large",
    label: "Grande photo",
    description: "En haut de la page catégorie. Recadrée en 1200 × 675 (16:9).",
    width: 1200,
    height: 675,
    className: "",
  },
] as const satisfies readonly {
  slot: CategoryPictureSlot;
  label: string;
  description: string;
  width: number;
  height: number;
  className: string;
}[];

/** Petite et grande photo d'une catégorie : chaque envoi s'enregistre tout de suite */
export function CategoryPicturesFields({ category }: { category: AdminCategory }) {
  const setPicture = useSetCategoryPicture();
  const deletePicture = useDeleteCategoryPicture();

  return (
    <div className="flex flex-col gap-4 sm:flex-row sm:items-start">
      {SLOTS.map(({ slot, label, description, width, height, className }) => {
        const picture = slot === "small" ? category.smallPicture : category.largePicture;
        return (
          <PictureField
            key={slot}
            label={label}
            description={description}
            picture={picture}
            width={width}
            height={height}
            className={className}
            onUpload={(file) => setPicture.mutateAsync({ categoryId: category.id, slot, file })}
            onDelete={picture ? () => deletePicture.mutateAsync({ categoryId: category.id, slot, picture }) : undefined}
          />
        );
      })}
    </div>
  );
}
