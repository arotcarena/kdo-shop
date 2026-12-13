"use client";

import { MultiPictureField } from "@/components/admin/common/multi-picture-field";
import {
  useAddProductPictures,
  useDeleteProductPicture,
  useReorderProductPictures,
} from "@/lib/admin/requests/mutations/pictures";
import type { AdminProduct } from "@/lib/admin/types";

/** Photos d'un produit : chaque action s'enregistre tout de suite, comme les autres champs */
export function ProductPicturesField({ product }: { product: AdminProduct }) {
  const addPictures = useAddProductPictures();
  const reorderPictures = useReorderProductPictures();
  const deletePicture = useDeleteProductPicture();

  return (
    <MultiPictureField
      label="Photos"
      description="JPEG, PNG ou WebP. Recadrées en carré de 1200 px et converties en WebP (100 Ko max) par l'API."
      pictures={product.pictures}
      onAdd={(files) => addPictures.mutateAsync({ productId: product.id, files })}
      onReorder={(pictureIds) => reorderPictures.mutateAsync({ productId: product.id, pictureIds })}
      onDelete={(picture) => deletePicture.mutateAsync({ productId: product.id, picture })}
    />
  );
}
