import { AdminLogo } from "./admin-logo";
import { AdminNav } from "./admin-nav";
import { UserMenu } from "./user-menu";

export function AdminSidebar() {
  return (
    <aside className="hidden w-64 shrink-0 flex-col gap-6 border-r p-4 lg:flex">
      <AdminLogo className="px-3 py-2" />
      <AdminNav />
      <UserMenu className="sticky bottom-4 mt-auto" />
    </aside>
  );
}
