import Link from "next/link";

import { cn } from "@/lib/admin/utils";

export function AdminLogo({ className, onClick }: { className?: string; onClick?: () => void }) {
  return (
    <Link href="/kfp-admin" onClick={onClick} className={cn("flex items-baseline gap-2", className)}>
      <span className="text-lg font-bold tracking-tight">kdo-shop</span>
      <span className="text-xs font-medium uppercase text-muted-foreground">Admin</span>
    </Link>
  );
}
