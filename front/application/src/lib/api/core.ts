/** Erreur HTTP renvoyée par l'API (statut non 2xx). */
export class ApiError extends Error {
  constructor(
    public readonly status: number,
    url: string,
  ) {
    super(`API ${status} sur ${url}`);
    this.name = "ApiError";
  }
}

/**
 * Appel JSON commun aux wrappers serveur et client.
 * Pas de validation à l'exécution (zod…) des réponses : l'API est la nôtre et
 * ses types sont décrits dans `types.ts`. On évite ainsi un coût de parsing à
 * chaque réponse. Zod sert à valider ce que l'utilisateur saisit (formulaires).
 */
export async function request<T>(url: string, init?: RequestInit): Promise<T> {
  const response = await fetch(url, init);
  if (!response.ok) {
    throw new ApiError(response.status, url);
  }
  return response.json() as Promise<T>;
}
