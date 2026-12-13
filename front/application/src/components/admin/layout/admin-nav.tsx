"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { Suspense } from "react";

import { cn } from "@/lib/admin/utils";

import { ADMIN_NAV_ITEMS } from "./nav-items";

type NavProps = { onNavigate?: () => void };

/**
 * Menu de l'admin. La section active dépend de l'URL (usePathname) : c'est
 * une donnée connue seulement à l'exécution sur les routes dynamiques
 * (/kfp-admin/produits/[id]…), d'où le Suspense. En attendant, les mêmes
 * liens s'affichent sans surbrillance.
 */
export function AdminNav({ onNavigate }: NavProps) {
  return (
    <Suspense fallback={<NavLinks pathname={null} onNavigate={onNavigate} />}>
      <ActiveNav onNavigate={onNavigate} />
    </Suspense>
  );
}

function ActiveNav({ onNavigate }: NavProps) {
  return <NavLinks pathname={usePathname()} onNavigate={onNavigate} />;
}

function NavLinks({ pathname, onNavigate }: NavProps & { pathname: string | null }) {
  return (
    <nav className="flex flex-col gap-1">
      {ADMIN_NAV_ITEMS.map((item) => {
        // Les sous-pages (ex. /kfp-admin/produits/…) gardent leur section en surbrillance
        const isActive =
          pathname !== null && (item.href === "/kfp-admin" ? pathname === item.href : pathname.startsWith(item.href));

        return (
          <Link
            key={item.href}
            href={item.href}
            onClick={onNavigate}
            className={cn(
              "flex items-center gap-2 rounded-lg px-3 py-2 text-sm font-medium text-muted-foreground hover:bg-muted hover:text-foreground",
              isActive && "bg-muted text-foreground",
            )}
          >
            <item.icon className="size-4" />
            {item.label}
          </Link>
        );
      })}
    </nav>
  );
}
