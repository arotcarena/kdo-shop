import type { PropsWithChildren } from "react";

import { cn } from "@/lib/admin/utils";

export function PageTitle({ className, children }: PropsWithChildren<{ className?: string }>) {
  return <h1 className={cn("text-lg font-semibold", className)}>{children}</h1>;
}
