import type { Metadata } from "next";

import "@/components/admin/admin.css";
import { AdminLayout } from "@/components/admin/layout";
import { QueryProvider } from "@/lib/query-client";

export const metadata: Metadata = {
  title: "Administration | kdo-shop",
  robots: { index: false, follow: false },
};

/** Accès protégé par src/proxy.ts (redirection vers /login sans token admin) */
export default function Layout({ children }: LayoutProps<"/kfp-admin">) {
  return (
    <QueryProvider>
      <AdminLayout>{children}</AdminLayout>
    </QueryProvider>
  );
}
