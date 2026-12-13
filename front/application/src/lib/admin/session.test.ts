import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { signToken } from "@/test/tokens";

vi.mock("server-only", () => ({}));

const { verifyAdminToken } = await import("./session");

const SECRET = "secret-de-test-de-32-caracteres-minimum";

beforeEach(() => {
  vi.stubEnv("JWT_SECRET", SECRET);
});

afterEach(() => {
  vi.unstubAllEnvs();
});

describe("verifyAdminToken", () => {
  it("accepte un token d'admin signé par l'API et non expiré", () => {
    expect(verifyAdminToken(signToken({ email: "a@b.c" }, SECRET))).toMatchObject({ email: "a@b.c" });
  });

  it("refuse un token signé avec un autre secret", () => {
    expect(verifyAdminToken(signToken({}, "un-autre-secret-de-32-caracteres-xx"))).toBeNull();
  });

  it("refuse un token dont le contenu a été modifié", () => {
    const [header, , signature] = signToken({ roles: [] }, SECRET).split(".");
    const [, forgedPayload] = signToken({ roles: ["ROLE_ADMIN"] }, "autre").split(".");
    expect(verifyAdminToken(`${header}.${forgedPayload}.${signature}`)).toBeNull();
  });

  it("refuse un token expiré ou sans le rôle admin", () => {
    expect(verifyAdminToken(signToken({ exp: Math.floor(Date.now() / 1000) - 1 }, SECRET))).toBeNull();
    expect(verifyAdminToken(signToken({ roles: ["ROLE_USER"] }, SECRET))).toBeNull();
  });

  it("refuse l'absence de token et les tokens mal formés", () => {
    expect(verifyAdminToken(undefined)).toBeNull();
    expect(verifyAdminToken("")).toBeNull();
    expect(verifyAdminToken("a.b")).toBeNull();
    expect(verifyAdminToken("a.b.c")).toBeNull();
  });

  it("refuse tout, en le signalant, si JWT_SECRET manque", () => {
    const error = vi.spyOn(console, "error").mockImplementation(() => {});
    vi.stubEnv("JWT_SECRET", "");
    expect(verifyAdminToken(signToken({}, SECRET))).toBeNull();
    expect(error).toHaveBeenCalledWith(expect.stringContaining("JWT_SECRET manquante"));
  });
});
