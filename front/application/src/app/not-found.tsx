import { NotFoundMessage } from "@/components/NotFoundMessage";
import { SiteShell } from "@/components/SiteShell";

/** URL qui ne correspond à aucune route : rendu hors du groupe (site), on remet le cadre du site */
export default function NotFound() {
  return (
    <SiteShell>
      <NotFoundMessage />
    </SiteShell>
  );
}
