import { FolderTreeIcon, LayoutDashboardIcon, PackageIcon } from "lucide-react";

export const ADMIN_NAV_ITEMS = [
  { label: "Tableau de bord", href: "/kfp-admin", icon: LayoutDashboardIcon },
  { label: "Produits", href: "/kfp-admin/produits", icon: PackageIcon },
  { label: "Catégories", href: "/kfp-admin/categories", icon: FolderTreeIcon },
];
