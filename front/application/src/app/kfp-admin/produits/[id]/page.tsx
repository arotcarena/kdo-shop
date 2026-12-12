import { Suspense } from "react";

import { FormSkeleton } from "@/components/admin/common/form-skeleton";
import { ProductEdit } from "@/components/admin/products/product-edit";

export default function ProductEditPage({ params }: PageProps<"/kfp-admin/produits/[id]">) {
  // params lu dans le Suspense : la coquille de la page est servie tout de suite
  return <Suspense fallback={<FormSkeleton />}>{params.then(({ id }) => <ProductEdit id={id} />)}</Suspense>;
}
