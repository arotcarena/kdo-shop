import { beforeEach, describe, expect, it, vi } from "vitest";

import type { CategoryMenuItem } from "./api/types";

vi.mock("next/cache", () => ({ cacheLife: vi.fn(), cacheTag: vi.fn() }));
vi.mock("./api/server", () => ({ apiServer: vi.fn(), apiServerOrNull: vi.fn() }));

const { cacheTag } = await import("next/cache");
const { apiServer, apiServerOrNull } = await import("./api/server");
const { getCategory, getCategoryProducts, getCategoryTree, getProduct } = await import("./catalog");

const item = (id: string, designation: string, parentId: string | null = null): CategoryMenuItem => ({
  id,
  parentId,
  slug: designation.toLowerCase(),
  designation,
});

beforeEach(() => {
  vi.mocked(apiServer).mockReset();
  vi.mocked(apiServerOrNull).mockReset();
});

describe("getCategoryTree", () => {
  it("reconstruit l'arbre à partir de la liste à plat, sans les ids", async () => {
    // Triée par désignation, comme le renvoie l'API : un enfant peut précéder son parent
    vi.mocked(apiServer).mockResolvedValue([
      item("3", "Bougies", "2"),
      item("2", "Décoration", "1"),
      item("4", "Gastronomie"),
      item("1", "Maison"),
      item("5", "Vases", "2"),
    ]);

    expect(await getCategoryTree()).toEqual([
      { slug: "gastronomie", designation: "Gastronomie", children: [] },
      {
        slug: "maison",
        designation: "Maison",
        children: [
          {
            slug: "décoration",
            designation: "Décoration",
            children: [
              { slug: "bougies", designation: "Bougies", children: [] },
              { slug: "vases", designation: "Vases", children: [] },
            ],
          },
        ],
      },
    ]);
    expect(apiServer).toHaveBeenCalledWith("/categories");
    expect(cacheTag).toHaveBeenCalledWith("categories");
  });

  it("donne un arbre vide sans catégorie", async () => {
    vi.mocked(apiServer).mockResolvedValue([]);
    expect(await getCategoryTree()).toEqual([]);
  });
});

describe("lectures du catalogue", () => {
  it("encode les slugs dans les URLs de l'API", async () => {
    vi.mocked(apiServerOrNull).mockResolvedValue(null);
    vi.mocked(apiServer).mockResolvedValue({ items: [], nextCursor: null });

    await getCategory("a/b?c");
    expect(apiServerOrNull).toHaveBeenLastCalledWith("/categories/a%2Fb%3Fc");
    await getProduct("été");
    expect(apiServerOrNull).toHaveBeenLastCalledWith("/products/%C3%A9t%C3%A9");
    await getCategoryProducts("bougies");
    expect(apiServer).toHaveBeenLastCalledWith("/categories/bougies/products");
  });

  it("étiquette les données pour que l'admin puisse invalider le cache", async () => {
    vi.mocked(apiServerOrNull).mockResolvedValue(null);
    vi.mocked(apiServer).mockResolvedValue({ items: [], nextCursor: null });

    await getCategory("bougies");
    expect(cacheTag).toHaveBeenLastCalledWith("categories", "category:bougies");
    await getCategoryProducts("bougies");
    expect(cacheTag).toHaveBeenLastCalledWith("products", "category-products:bougies");
    await getProduct("bougie");
    expect(cacheTag).toHaveBeenLastCalledWith("products", "product:bougie");
  });

  it("renvoie null pour un produit ou une catégorie inconnus", async () => {
    vi.mocked(apiServerOrNull).mockResolvedValue(null);
    expect(await getProduct("inconnu")).toBeNull();
    expect(await getCategory("inconnue")).toBeNull();
  });
});
