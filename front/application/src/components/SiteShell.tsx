import type { ReactNode } from "react";

import { Header } from "./Header";

/** Cadre des pages du site public : header + contenu */
export function SiteShell({ children }: { children: ReactNode }) {
  return (
    <div className="min-h-svh bg-neutral-50 text-neutral-900">
      <Header />
      <main className="mx-auto max-w-6xl px-4 py-8">{children}</main>
    </div>
  );
}
