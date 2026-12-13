import type { Metadata } from "next";

import "./globals.css";

export const metadata: Metadata = {
  title: "kdo-shop",
};

/**
 * Layout racine : uniquement <html> et <body>. Le site public (groupe `(site)`,
 * avec son header) et l'admin (`/kfp-admin`, `/login`) ont chacun leur layout.
 */
export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html lang="fr">
      <body className="antialiased">{children}</body>
    </html>
  );
}
