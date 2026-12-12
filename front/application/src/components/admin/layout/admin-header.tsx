import { AdminLogo } from "./admin-logo";
import { AdminNavDrawer } from "./admin-nav-drawer";
import { BackToSiteLink } from "./back-to-site-link";

/** Header mobile (la sidebar le remplace à partir de lg) */
export function AdminHeader() {
  return (
    <header className="relative flex items-center justify-between border-b px-4 py-3 lg:hidden">
      <AdminNavDrawer />
      <AdminLogo className="absolute left-1/2 -translate-x-1/2" />
      <BackToSiteLink iconOnly />
    </header>
  );
}
