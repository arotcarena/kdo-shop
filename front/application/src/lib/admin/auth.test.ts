// @vitest-environment jsdom
import { afterEach, describe, expect, it } from "vitest";

import { signToken } from "@/test/tokens";

import { AUTH_COOKIE_NAME, clearAuthToken, getAuthToken, setAuthToken } from "./auth";

afterEach(() => {
  clearAuthToken();
});

describe("token de l'admin dans un cookie", () => {
  it("est enregistré puis relu", () => {
    const token = signToken({}, "secret");
    setAuthToken(token);
    expect(getAuthToken()).toBe(token);
    expect(document.cookie).toContain(`${AUTH_COOKIE_NAME}=`);
  });

  it("est retrouvé parmi d'autres cookies", () => {
    document.cookie = "autre=1; path=/";
    const token = signToken({}, "secret");
    setAuthToken(token);
    expect(getAuthToken()).toBe(token);
    document.cookie = "autre=; path=/; max-age=0";
  });

  it("disparaît à la déconnexion", () => {
    setAuthToken(signToken({}, "secret"));
    clearAuthToken();
    expect(getAuthToken()).toBeUndefined();
  });

  it("n'est pas gardé s'il est déjà expiré", () => {
    setAuthToken(signToken({ exp: Math.floor(Date.now() / 1000) - 10 }, "secret"));
    expect(getAuthToken()).toBeUndefined();
  });
});
