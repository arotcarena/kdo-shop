import "server-only";

import { createHmac, timingSafeEqual } from "node:crypto";

import { ROLE_ADMIN, type TokenPayload, decodeTokenPayload } from "./token";

/**
 * Vérifie côté serveur Next qu'un token a bien été signé par l'API (même
 * JWT_SECRET, lu dans le .env) et qu'il appartient à un admin non expiré.
 * Un simple calcul HMAC en mémoire : aucun appel à l'API.
 */
export function verifyAdminToken(token: string | undefined): TokenPayload | null {
  const secret = process.env.JWT_SECRET;
  if (!secret) {
    // Sans secret, aucun token ne peut être vérifié : l'admin renverrait vers
    // /login en boucle sans explication. On le signale clairement.
    console.error(
      "JWT_SECRET manquante côté front : impossible de vérifier les tokens de l'admin. " +
        "Ajoutez-la au .env puis recréez le conteneur (docker compose up -d).",
    );
    return null;
  }
  if (!token) return null;

  const [header, payload, signature] = token.split(".");
  if (!header || !payload || !signature) return null;

  const expected = createHmac("sha256", secret).update(`${header}.${payload}`).digest();
  const received = Buffer.from(signature, "base64url");
  if (received.length !== expected.length || !timingSafeEqual(received, expected)) return null;

  const claims = decodeTokenPayload(token);
  if (!claims || claims.exp <= Date.now() / 1000 || !claims.roles.includes(ROLE_ADMIN)) return null;
  return claims;
}
