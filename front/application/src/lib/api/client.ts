import { request } from "./core";

/**
 * URL publique de l'API, appelée directement par le navigateur (CORS autorisé
 * côté API) : pas de détour par le serveur Next, donc un saut réseau de moins.
 */
export const API_URL = process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:8080";

/**
 * Appel à l'API depuis le navigateur, à utiliser dans les `queryFn` de
 * TanStack Query. Passer le `signal` fourni par TanStack pour annuler les
 * requêtes devenues inutiles.
 */
export function apiClient<T>(path: string, init?: { signal?: AbortSignal }): Promise<T> {
  return request<T>(`${API_URL}${path}`, init);
}
