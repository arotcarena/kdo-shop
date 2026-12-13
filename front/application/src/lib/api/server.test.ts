import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("server-only", () => ({}));

const { apiServer, apiServerOrNull } = await import("./server");

afterEach(() => {
  vi.unstubAllGlobals();
});

const respond = (status: number, body: unknown = {}) =>
  vi.stubGlobal("fetch", vi.fn(async () => Response.json(body, { status })));

describe("apiServer", () => {
  it("appelle l'API par son URL interne", async () => {
    const fetchMock = vi.fn(async () => Response.json([]));
    vi.stubGlobal("fetch", fetchMock);
    await apiServer("/categories");
    expect(fetchMock).toHaveBeenCalledWith(`${process.env.API_URL ?? "http://api:8080"}/categories`, undefined);
  });
});

describe("apiServerOrNull", () => {
  it("renvoie la réponse", async () => {
    respond(200, { slug: "bougies" });
    await expect(apiServerOrNull("/categories/bougies")).resolves.toEqual({ slug: "bougies" });
  });

  it("renvoie null sur une 404 (→ page introuvable)", async () => {
    respond(404);
    await expect(apiServerOrNull("/categories/inconnue")).resolves.toBeNull();
  });

  it("laisse passer les autres erreurs", async () => {
    respond(500);
    await expect(apiServerOrNull("/categories/x")).rejects.toMatchObject({ status: 500 });
  });
});
