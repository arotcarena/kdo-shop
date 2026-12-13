import { cacheLife, cacheTag } from "next/cache";

import { apiServer, apiServerOrNull } from "./api/server";
import type { Category, CategoryMenuItem, Page, Product, ProductCard } from "./api/types";

/**
 * Lectures du catalogue côté serveur, toutes en `'use cache'` :
 * - le résultat est gardé en cache par Next, l'API n'est appelée qu'une fois
 *   par période de revalidation, quel que soit le nombre de visiteurs ;
 * - les pages qui les utilisent sont prérendues en statique (HTML prêt à
 *   servir) puis rafraîchies en arrière-plan (stale-while-revalidate).
 *
 * Durées : 'hours' pour les catégories (changent rarement), 'minutes' pour ce
 * qui contient des prix (une remise qui expire doit disparaître vite).
 * Les tags permettront d'invalider à la demande (revalidateTag) quand
 * l'admin modifiera le catalogue.
 */

/** Nœud de l'arbre du menu : uniquement ce que le menu affiche */
export type MenuNode = {
  slug: string;
  designation: string;
  children: MenuNode[];
};

/** Arbre complet des catégories (menu du header et drawer mobile) */
export async function getCategoryTree(): Promise<MenuNode[]> {
  "use cache";
  cacheLife("hours");
  cacheTag("categories");

  const items = await apiServer<CategoryMenuItem[]>("/categories");
  return buildTree(items);
}

/**
 * Liste à plat (triée par désignation par l'API) → arbre, en une passe.
 * Fait ici, dans la fonction en cache, et non dans le navigateur : calculé une
 * fois par période de cache, et le client reçoit un arbre compact, sans ids.
 */
function buildTree(items: CategoryMenuItem[]): MenuNode[] {
  const nodes = new Map<string, MenuNode>();
  for (const item of items) {
    nodes.set(item.id, { slug: item.slug, designation: item.designation, children: [] });
  }
  const roots: MenuNode[] = [];
  for (const item of items) {
    const node = nodes.get(item.id)!;
    const parent = item.parentId ? nodes.get(item.parentId) : undefined;
    (parent ? parent.children : roots).push(node);
  }
  return roots;
}

export async function getCategory(slug: string): Promise<Category | null> {
  "use cache";
  cacheLife("hours");
  cacheTag("categories", `category:${slug}`);

  return apiServerOrNull<Category>(`/categories/${encodeURIComponent(slug)}`);
}

/** Première page des produits d'une catégorie (les suivantes : côté client) */
export async function getCategoryProducts(slug: string): Promise<Page<ProductCard>> {
  "use cache";
  cacheLife("minutes");
  cacheTag("products", `category-products:${slug}`);

  return apiServer<Page<ProductCard>>(`/categories/${encodeURIComponent(slug)}/products`);
}

export async function getProduct(slug: string): Promise<Product | null> {
  "use cache";
  cacheLife("minutes");
  cacheTag("products", `product:${slug}`);

  return apiServerOrNull<Product>(`/products/${encodeURIComponent(slug)}`);
}
