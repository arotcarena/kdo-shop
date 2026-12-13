import { describe, expect, it } from "vitest";

import { signToken } from "@/test/tokens";
import { decodeTokenPayload } from "./token";

describe("decodeTokenPayload", () => {
  it("lit le contenu du token, accents compris", () => {
    const token = signToken({ email: "hélène@kdo-shop.fr", roles: ["ROLE_ADMIN"], exp: 2_000_000_000 }, "secret");
    expect(decodeTokenPayload(token)).toMatchObject({
      email: "hélène@kdo-shop.fr",
      roles: ["ROLE_ADMIN"],
      exp: 2_000_000_000,
    });
  });

  it("renvoie null pour un token illisible", () => {
    expect(decodeTokenPayload("")).toBeNull();
    expect(decodeTokenPayload("sans-point")).toBeNull();
    expect(decodeTokenPayload("a.pas-du-json.c")).toBeNull();
    expect(decodeTokenPayload("a.%%%.c")).toBeNull();
  });
});
