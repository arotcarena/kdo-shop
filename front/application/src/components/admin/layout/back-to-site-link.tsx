import { SquareArrowOutUpLeftIcon } from "lucide-react";

import { AdminButton } from "@/components/admin/ui/admin-button";

/**
 * Retour au site public par un lien classique (<a>, pas next/link) : la page
 * est rechargée, et les styles de l'admin ne suivent pas sur le site.
 */
export function BackToSiteLink({ iconOnly = false }: { iconOnly?: boolean }) {
  return (
    <AdminButton
      variant="light"
      size={iconOnly ? "icon" : "default"}
      className="gap-2"
      aria-label="Retour au site"
      // eslint-disable-next-line @next/next/no-html-link-for-pages -- rechargement complet voulu
      render={<a href="/" />}
    >
      <SquareArrowOutUpLeftIcon className="size-4" />
      {!iconOnly && <span className="text-sm text-muted-foreground">Retour au site</span>}
    </AdminButton>
  );
}
