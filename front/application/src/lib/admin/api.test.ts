// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { API_URL } from "@/lib/api/client";
import { signToken } from "@/test/tokens";

import { AdminApiError, adminRequest } from "./api";
import { clearAuthToken, getAuthToken, setAuthToken } from "./auth";

const fetchMock = vi.fn<typeof fetch>();
const assign = vi.fn();
const token = signToken({}, "secret");

beforeEach(() => {
  fetchMock.mockReset();
  vi.stubGlobal("fetch", fetchMock);
  vi.stubGlobal("location", { ...window.location, pathname: "/kfp-admin/produits", assign });
  setAuthToken(token);
});

afterEach(() => {
  vi.unstubAllGlobals();
  assign.mockReset();
  clearAuthToken();
});

const lastCall = () => {
  const [url, init] = fetchMock.mock.lastCall!;
  return { url, init: init!, headers: init!.headers as Record<string, string> };
};

describe("adminRequest", () => {
  it("envoie le token et lit la réponse JSON", async () => {
    fetchMock.mockResolvedValue(Response.json({ id: "1" }));
    await expect(adminRequest("/admin/products/1")).resolves.toEqual({ id: "1" });

    const { url, init, headers } = lastCall();
    expect(url).toBe(`${API_URL}/admin/products/1`);
    expect(init.method).toBe("GET");
    expect(headers.Authorization).toBe(`Bearer ${token}`);
    expect(init.body).toBeUndefined();
  });

  it("envoie un corps en JSON", async () => {
    fetchMock.mockResolvedValue(Response.json({}));
    await adminRequest("/admin/products/1", { method: "PATCH", body: { designation: "Bougie" } });
    const { init, headers } = lastCall();
    expect(init.method).toBe("PATCH");
    expect(headers["Content-Type"]).toBe("application/json");
    expect(init.body).toBe('{"designation":"Bougie"}');
  });

  it("envoie un FormData tel quel (le navigateur pose le Content-Type multipart)", async () => {
    fetchMock.mockResolvedValue(Response.json({}));
    const form = new FormData();
    form.append("files", new File(["x"], "a.png"));
    await adminRequest("/admin/products/1/pictures", { method: "POST", body: form });
    const { init, headers } = lastCall();
    expect(init.body).toBe(form);
    expect(headers["Content-Type"]).toBeUndefined();
  });

  it("renvoie undefined sur une 204", async () => {
    fetchMock.mockResolvedValue(new Response(null, { status: 204 }));
    await expect(adminRequest("/admin/products/1", { method: "DELETE" })).resolves.toBeUndefined();
  });

  it("transmet le message et les violations de l'API", async () => {
    fetchMock.mockResolvedValue(
      Response.json(
        { error: "Données invalides", violations: [{ field: "slug", message: "Ce slug est déjà utilisé." }] },
        { status: 422 },
      ),
    );
    const error = await adminRequest("/admin/products/1", { method: "PATCH", body: {} }).catch((e: unknown) => e);
    expect(error).toBeInstanceOf(AdminApiError);
    expect(error).toMatchObject({
      status: 422,
      message: "Données invalides",
      violations: [{ field: "slug", message: "Ce slug est déjà utilisé." }],
    });
  });

  it("donne un message générique si la réponse d'erreur n'est pas du JSON", async () => {
    fetchMock.mockResolvedValue(new Response("Bad gateway", { status: 502 }));
    await expect(adminRequest("/admin/products")).rejects.toMatchObject({
      status: 502,
      message: "Erreur inattendue",
      violations: [],
    });
  });

  it("déconnecte et renvoie vers la connexion sur une 401 (session expirée)", async () => {
    fetchMock.mockResolvedValue(Response.json({ error: "Authentification requise" }, { status: 401 }));
    await expect(adminRequest("/admin/products")).rejects.toMatchObject({ status: 401 });
    expect(getAuthToken()).toBeUndefined();
    expect(assign).toHaveBeenCalledWith("/login?redirect=%2Fkfp-admin%2Fproduits");
  });
});
