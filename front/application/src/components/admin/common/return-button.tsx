import { ArrowLeftIcon } from "lucide-react";
import Link from "next/link";
import type { PropsWithChildren } from "react";

import { AdminButton } from "@/components/admin/ui/admin-button";

/** Bouton « Retour » en bas des pages d'édition (comme cbdsiv) */
export function ReturnButton({ target, children }: PropsWithChildren<{ target: string }>) {
  return (
    <div className="my-5">
      <AdminButton variant="outline" className="w-full gap-2 lg:w-auto" render={<Link href={target} />}>
        <ArrowLeftIcon className="size-4" />
        {children}
      </AdminButton>
    </div>
  );
}
