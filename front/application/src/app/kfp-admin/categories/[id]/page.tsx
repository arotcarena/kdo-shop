import { Suspense } from "react";

import { CategoryEdit } from "@/components/admin/categories/category-edit";
import { FormSkeleton } from "@/components/admin/common/form-skeleton";

export default function CategoryEditPage({ params }: PageProps<"/kfp-admin/categories/[id]">) {
  return <Suspense fallback={<FormSkeleton />}>{params.then(({ id }) => <CategoryEdit id={id} />)}</Suspense>;
}
