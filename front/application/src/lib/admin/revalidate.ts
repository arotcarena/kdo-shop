"use server";

import { revalidateTag } from "next/cache";
import { cookies } from "next/headers";

import { AUTH_COOKIE_NAME } from "./auth";
import { verifyAdminToken } from "./session";

/** Tags posés par les lectures en cache du site (voir lib/catalog.ts) */
export type CatalogTag = "products" | "categories";

const ALLOWED_TAGS: readonly CatalogTag[] = ["products", "categories"];

/**
 * Appelé par l'admin après chaque modification réussie dans l'API : marque
 * comme périmées les données en cache du site public qui en dépendent.
 *
 * `expire: 0` : le prochain visiteur d'une page concernée attend un rendu
 * (quelques dizaines de ms) au lieu de recevoir l'ancienne version, pour
 * qu'un prix ou un produit modifié ne soit jamais servi périmé.
 *
 * Une server action est un point d'entrée public : on revérifie ici que
 * l'appelant est bien un admin (token signé par l'API).
 */
export async function revalidateCatalog(tags: CatalogTag[]): Promise<void> {
  const token = (await cookies()).get(AUTH_COOKIE_NAME)?.value;
  if (!verifyAdminToken(token)) {
    throw new Error("Accès refusé");
  }
  for (const tag of tags) {
    if (ALLOWED_TAGS.includes(tag)) {
      revalidateTag(tag, { expire: 0 });
    }
  }
}
