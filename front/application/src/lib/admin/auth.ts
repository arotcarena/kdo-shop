/**
 * Token de connexion de l'admin, stocké dans un cookie (comme notaire-martin) :
 * - le navigateur le lit pour l'envoyer à l'API (`Authorization: Bearer`) ;
 * - le serveur Next le lit dans `proxy.ts` (redirection vers /login) et dans
 *   les server actions (revalidation du cache du site).
 */
import { decodeTokenPayload } from "./token";

export const AUTH_COOKIE_NAME = "kdo_admin_token";

export function getAuthToken(): string | undefined {
  if (typeof document === "undefined") return undefined;
  return document.cookie
    .split("; ")
    .find((row) => row.startsWith(`${AUTH_COOKIE_NAME}=`))
    ?.split("=")[1];
}

export function setAuthToken(token: string): void {
  // Le cookie expire en même temps que le token
  const exp = decodeTokenPayload(token)?.exp;
  const maxAge = exp ? Math.max(0, exp - Math.floor(Date.now() / 1000)) : 0;
  const secure = location.protocol === "https:" ? "; Secure" : "";
  document.cookie = `${AUTH_COOKIE_NAME}=${token}; path=/; max-age=${maxAge}; SameSite=Lax${secure}`;
}

export function clearAuthToken(): void {
  document.cookie = `${AUTH_COOKIE_NAME}=; path=/; max-age=0; SameSite=Lax`;
}
