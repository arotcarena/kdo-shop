import type { Metadata } from "next";

import "@/components/admin/admin.css";
import { AuthLayout } from "@/components/admin/auth-layout";
import { QueryProvider } from "@/lib/query-client";

export const metadata: Metadata = {
  title: "Connexion | kdo-shop",
  robots: { index: false, follow: false },
};

export default function Layout({ children }: LayoutProps<"/login">) {
  return (
    <QueryProvider>
      <AuthLayout>{children}</AuthLayout>
    </QueryProvider>
  );
}
