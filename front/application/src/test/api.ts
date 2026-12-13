import { vi } from "vitest";

/** Requête reçue par la fausse API */
export type ApiCall = {
  method: string;
  /** Chemin et paramètres, sans l'origine : "/admin/products?page=1" */
  path: string;
  /** Corps JSON décodé, ou le FormData tel quel */
  body: unknown;
};

type Handler = (call: ApiCall) => Response | Promise<Response> | undefined;

/**
 * Remplace `fetch` par une fausse API : `handler` répond à chaque requête
 * (undefined → 404). Renvoie la liste des requêtes reçues, dans l'ordre.
 * À annuler avec `vi.unstubAllGlobals()`.
 */
export function mockApi(handler: Handler): ApiCall[] {
  const calls: ApiCall[] = [];
  vi.stubGlobal(
    "fetch",
    vi.fn(async (input: string | URL | Request, init?: RequestInit) => {
      const url = new URL(String(input));
      const body =
        init?.body instanceof FormData ? init.body : typeof init?.body === "string" ? JSON.parse(init.body) : undefined;
      const call = { method: init?.method ?? "GET", path: url.pathname + url.search, body };
      calls.push(call);
      return (await handler(call)) ?? Response.json({ error: "Ressource introuvable" }, { status: 404 });
    }),
  );
  return calls;
}

/** Réponse d'erreur de validation (422) de l'API */
export function violations(...items: { field: string; message: string }[]): Response {
  return Response.json({ error: "Données invalides", violations: items }, { status: 422 });
}
