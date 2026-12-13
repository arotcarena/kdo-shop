import { afterEach, describe, expect, it, vi } from "vitest";

import { ApiError, request } from "./core";

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("request", () => {
  it("renvoie le JSON d'une réponse 2xx", async () => {
    const fetchMock = vi.fn(async () => Response.json({ items: [1] }));
    vi.stubGlobal("fetch", fetchMock);
    const signal = new AbortController().signal;

    await expect(request("http://api/x", { signal })).resolves.toEqual({ items: [1] });
    expect(fetchMock).toHaveBeenCalledWith("http://api/x", { signal });
  });

  it("lève une ApiError avec le statut sinon", async () => {
    vi.stubGlobal("fetch", vi.fn(async () => new Response("non", { status: 404 })));

    const error = await request("http://api/x").catch((e: unknown) => e);
    expect(error).toBeInstanceOf(ApiError);
    expect(error).toMatchObject({ status: 404, message: "API 404 sur http://api/x" });
  });
});
