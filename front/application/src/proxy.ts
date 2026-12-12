import { type NextRequest, NextResponse } from "next/server";

import { AUTH_COOKIE_NAME } from "@/lib/admin/auth";
import { verifyAdminToken } from "@/lib/admin/session";

/**
 * Protège l'admin : sans token admin valide (signature vérifiée avec
 * JWT_SECRET, non expiré, ROLE_ADMIN), redirection vers /login.
 * Ne tourne QUE sur les URLs de l'admin (matcher) : aucun coût pour le site public.
 * L'API revérifie le token à chaque appel : ceci n'est qu'une barrière d'affichage.
 */
export function proxy(request: NextRequest) {
  const token = request.cookies.get(AUTH_COOKIE_NAME)?.value;
  if (verifyAdminToken(token)) {
    return NextResponse.next();
  }
  const login = new URL("/login", request.url);
  login.searchParams.set("redirect", request.nextUrl.pathname);
  return NextResponse.redirect(login);
}

export const config = {
  matcher: ["/kfp-admin", "/kfp-admin/:path*"],
};
