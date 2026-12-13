import Link from "next/link";

import { PageTitle } from "@/components/admin/common/page-title";
import { ADMIN_NAV_ITEMS } from "@/components/admin/layout/nav-items";
import { Card, CardHeader, CardTitle } from "@/components/admin/ui/card";

/** Tableau de bord : pour l'instant, un accès rapide aux sections */
export function Dashboard() {
  return (
    <div className="flex flex-col gap-6">
      <PageTitle className="mt-2 xl:mt-5">Tableau de bord</PageTitle>
      <ul className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-3">
        {ADMIN_NAV_ITEMS.filter((item) => item.href !== "/kfp-admin").map((item) => (
          <li key={item.href}>
            <Link href={item.href}>
              <Card className="transition-colors hover:bg-muted">
                <CardHeader className="flex flex-row items-center gap-3">
                  <item.icon className="size-5 text-muted-foreground" />
                  <CardTitle>{item.label}</CardTitle>
                </CardHeader>
              </Card>
            </Link>
          </li>
        ))}
      </ul>
    </div>
  );
}
