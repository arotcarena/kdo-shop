import { AdminHeader } from "./admin-header";
import { AdminSidebar } from "./admin-sidebar";
import { BackToSiteLink } from "./back-to-site-link";

/** Cadre des pages /kfp-admin (repris de notaire-martin) */
export function AdminLayout({ children }: { children: React.ReactNode }) {
  return (
    <div data-admin className="flex min-h-svh flex-col bg-background text-foreground lg:flex-row">
      <AdminSidebar />

      {/* min-w-0 : sinon un contenu large étirerait la colonne au-delà de l'écran */}
      <div className="flex min-w-0 flex-1 flex-col">
        <AdminHeader />
        <main className="flex-1 p-4 lg:p-6">{children}</main>
        <footer className="flex justify-center border-t py-4">
          <BackToSiteLink />
        </footer>
      </div>
    </div>
  );
}
