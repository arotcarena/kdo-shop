import { describe, expect, it } from "vitest";

import type { CategoryOption } from "@/lib/admin/types";

import { parentOptions } from "./category-parent-options";
import { ROOT_VALUE, categoryCreateSchema, categorySchema } from "./category-schema";

const option = (id: string, path: string, parentId: string | null = null): CategoryOption => ({
  id,
  parentId,
  designation: path.split(" › ").at(-1)!,
  path,
  depth: path.split(" › ").length - 1,
});

// Dans l'ordre de l'arbre, comme les donne useGetCategoryOptions
const options = [
  option("art", "Art"),
  option("maison", "Maison"),
  option("deco", "Maison › Décoration", "maison"),
  option("bougies", "Maison › Décoration › Bougies", "deco"),
  option("vases", "Maison › Vases", "maison"),
];

describe("parentOptions", () => {
  it("propose « aucune » puis toutes les catégories avec leur chemin", () => {
    expect(parentOptions(options)).toEqual([
      { value: ROOT_VALUE, label: "Aucune (catégorie racine)" },
      { value: "art", label: "Art" },
      { value: "maison", label: "Maison" },
      { value: "deco", label: "Maison › Décoration" },
      { value: "bougies", label: "Maison › Décoration › Bougies" },
      { value: "vases", label: "Maison › Vases" },
    ]);
  });

  it("exclut la catégorie elle-même et toute sa branche", () => {
    expect(parentOptions(options, "maison").map((o) => o.value)).toEqual([ROOT_VALUE, "art"]);
    expect(parentOptions(options, "deco").map((o) => o.value)).toEqual([ROOT_VALUE, "art", "maison", "vases"]);
    expect(parentOptions(options, "bougies").map((o) => o.value)).not.toContain("bougies");
  });
});

describe("formulaires catégorie", () => {
  const valid = {
    designation: "Maison",
    slug: "maison",
    parentId: ROOT_VALUE,
    shortDescription: "",
    longDescription: "",
    metaTitle: "",
    metaDescription: "",
  };

  it("valide les mêmes règles que l'API", () => {
    expect(categorySchema.safeParse(valid).success).toBe(true);
    expect(categorySchema.safeParse({ ...valid, designation: " " }).success).toBe(false);
    expect(categorySchema.safeParse({ ...valid, slug: "Maison" }).success).toBe(false);
  });

  it("la création demande la désignation et le parent", () => {
    expect(categoryCreateSchema.safeParse({ designation: "Maison", parentId: ROOT_VALUE }).success).toBe(true);
    expect(categoryCreateSchema.safeParse({ designation: "", parentId: ROOT_VALUE }).success).toBe(false);
  });
});
