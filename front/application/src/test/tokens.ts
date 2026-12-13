import { createHmac } from "node:crypto";

import type { TokenPayload } from "@/lib/admin/token";

/**
 * Outil des tests (jamais importé par l'application) : un JWT HS256 signé
 * comme ceux de l'API.
 */
export function signToken(payload: Partial<TokenPayload>, secret: string): string {
  const encode = (value: unknown) => Buffer.from(JSON.stringify(value)).toString("base64url");
  const claims: TokenPayload = {
    sub: "0193a5f0-0000-7000-8000-000000000000",
    email: "admin@kdo-shop.fr",
    roles: ["ROLE_ADMIN"],
    exp: Math.floor(Date.now() / 1000) + 3600,
    ...payload,
  };
  const unsigned = `${encode({ alg: "HS256", typ: "JWT" })}.${encode(claims)}`;
  return `${unsigned}.${createHmac("sha256", secret).update(unsigned).digest("base64url")}`;
}
