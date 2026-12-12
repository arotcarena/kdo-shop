import "server-only";

import { ApiError, request } from "./core";

/**
 * URL de l'API vue depuis le serveur Next (réseau Docker interne : le nom du
 * service `api`). Jamais exposée au navigateur.
 */
const API_URL = process.env.API_URL ?? "http://api:8080";

/**
 * Appel à l'API depuis le serveur (Server Components, generateMetadata…).
 * À utiliser à l'intérieur d'une fonction `'use cache'` (voir lib/catalog.ts)
 * pour que le résultat soit mis en cache et inclus dans les pages statiques.
 */
export function apiServer<T>(path: string): Promise<T> {
  return request<T>(`${API_URL}${path}`);
}

/** Comme `apiServer`, mais renvoie `null` sur une 404 (→ `notFound()`). */
export async function apiServerOrNull<T>(path: string): Promise<T | null> {
  try {
    return await apiServer<T>(path);
  } catch (error) {
    if (error instanceof ApiError && error.status === 404) {
      return null;
    }
    throw error;
  }
}
