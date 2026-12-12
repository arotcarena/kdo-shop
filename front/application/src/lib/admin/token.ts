/**
 * Lecture du contenu (payload) d'un token JWT de l'API, SANS vérifier sa
 * signature : sert à l'affichage (email, rôles) côté client. La vérification
 * réelle est faite par l'API à chaque appel, et par `session.ts` côté serveur
 * Next (proxy, server actions).
 */

export const ROLE_ADMIN = "ROLE_ADMIN";

export type TokenPayload = {
  /** Id de l'utilisateur */
  sub: string;
  email: string;
  roles: string[];
  /** Expiration (secondes Unix) */
  exp: number;
};

export function decodeTokenPayload(token: string): TokenPayload | null {
  const payload = token.split(".")[1];
  if (!payload) return null;
  try {
    const base64 = payload.replace(/-/g, "+").replace(/_/g, "/");
    // atob() donne un caractère par octet : on décode les octets en UTF-8
    const bytes = Uint8Array.from(atob(base64), (char) => char.charCodeAt(0));
    return JSON.parse(new TextDecoder().decode(bytes)) as TokenPayload;
  } catch {
    return null;
  }
}
