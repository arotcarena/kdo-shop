import { API_URL } from "@/lib/api/client";

import { clearAuthToken, getAuthToken } from "./auth";

/** Erreur de validation d'un champ, renvoyée par l'API (422) */
export type ApiViolation = {
  /** Nom du champ, en camelCase comme dans le JSON envoyé */
  field: string;
  message: string;
};

export class AdminApiError extends Error {
  constructor(
    public readonly status: number,
    message: string,
    public readonly violations: ApiViolation[] = [],
  ) {
    super(message);
    this.name = "AdminApiError";
  }
}

type AdminRequestOptions = {
  method?: "GET" | "POST" | "PUT" | "PATCH" | "DELETE";
  /** Envoyé en JSON, sauf un FormData (upload de fichiers) envoyé en multipart/form-data */
  body?: unknown;
  signal?: AbortSignal;
};

/**
 * Appel à l'API depuis l'admin (navigateur) : ajoute le token
 * (`Authorization: Bearer`), envoie et lit du JSON.
 * - 401 (token absent ou expiré) : déconnexion et retour à /login ;
 * - autre erreur : `AdminApiError` avec le message et les violations par champ.
 */
export async function adminRequest<T>(path: string, { method = "GET", body, signal }: AdminRequestOptions = {}): Promise<T> {
  const token = getAuthToken();
  const headers: Record<string, string> = {};
  if (token) headers.Authorization = `Bearer ${token}`;
  const isForm = body instanceof FormData;
  // FormData : le navigateur pose lui-même le Content-Type (avec la boundary du multipart)
  if (body !== undefined && !isForm) headers["Content-Type"] = "application/json";

  const response = await fetch(`${API_URL}${path}`, {
    method,
    headers,
    body: body === undefined ? undefined : isForm ? body : JSON.stringify(body),
    signal,
  });

  if (response.status === 401) {
    clearAuthToken();
    // Hors d'un composant (pas de router ici) : rechargement complet vers la connexion
    // eslint-disable-next-line @next/next/no-location-assign-relative-destination
    window.location.assign(`/login?redirect=${encodeURIComponent(window.location.pathname)}`);
    throw new AdminApiError(401, "Session expirée");
  }
  if (!response.ok) {
    const data = (await response.json().catch(() => null)) as { error?: string; violations?: ApiViolation[] } | null;
    throw new AdminApiError(response.status, data?.error ?? "Erreur inattendue", data?.violations ?? []);
  }
  if (response.status === 204) {
    return undefined as T;
  }
  return response.json() as Promise<T>;
}
