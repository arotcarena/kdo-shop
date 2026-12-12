import { ArrowLeftIcon } from "lucide-react";

/** Cadre de la page de connexion (repris de notaire-martin) */
export function AuthLayout({ children }: { children: React.ReactNode }) {
  return (
    <div data-admin className="flex min-h-svh flex-col bg-background p-4 text-foreground">
      {/* <a> et non next/link : rechargement complet, sans les styles de l'admin */}
      {/* eslint-disable-next-line @next/next/no-html-link-for-pages */}
      <a
        href="/"
        className="inline-flex items-center gap-1 self-start text-sm text-muted-foreground hover:text-foreground"
      >
        <ArrowLeftIcon className="size-4" />
        Retour à l&apos;accueil
      </a>

      <div className="my-6 flex flex-1 flex-col items-center justify-center gap-6">
        <p className="text-2xl font-bold tracking-tight">kdo-shop</p>
        {children}
      </div>
    </div>
  );
}
