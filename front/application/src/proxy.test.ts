import { NextRequest } from "next/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { AUTH_COOKIE_NAME } from "./lib/admin/auth";
import { signToken } from "@/test/tokens";

vi.mock("server-only", () => ({}));

const { config, proxy } = await import("./proxy");

const SECRET = "secret-de-test-de-32-caracteres-minimum";

beforeEach(() => {
  vi.stubEnv("JWT_SECRET", SECRET);
});

afterEach(() => {
  vi.unstubAllEnvs();
});

function requestTo(path: string, token?: string): NextRequest {
  const request = new NextRequest(`http://localhost:3000${path}`);
  if (token) request.cookies.set(AUTH_COOKIE_NAME, token);
  return request;
}

describe("proxy de l'admin", () => {
  it("laisse passer un admin connecté", () => {
    const response = proxy(requestTo("/kfp-admin/produits", signToken({}, SECRET)));
    expect(response.headers.get("location")).toBeNull();
    expect(response.headers.get("x-middleware-next")).toBe("1");
  });

  it("renvoie vers la connexion, qui ramènera à la page demandée", () => {
    for (const token of [undefined, "invalide", signToken({ roles: [] }, SECRET)]) {
      const response = proxy(requestTo("/kfp-admin/produits/42", token));
      expect(response.status).toBe(307);
      const location = new URL(response.headers.get("location")!);
      expect(location.pathname).toBe("/login");
      expect(location.searchParams.get("redirect")).toBe("/kfp-admin/produits/42");
    }
  });

  it("ne tourne que sur les URLs de l'admin", () => {
    expect(config.matcher).toEqual(["/kfp-admin", "/kfp-admin/:path*"]);
  });
});
