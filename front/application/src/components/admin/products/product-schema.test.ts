import { describe, expect, it } from "vitest";

import { productCreateSchema, productSchema } from "./product-schema";

const valid = {
  designation: "Bougie",
  slug: "bougie",
  shortDescription: "",
  longDescription: "",
  metaTitle: "",
  metaDescription: "",
  priceStandard: "12,90",
  priceDiscount: "",
  priceDiscountExpiresAt: "",
};

/** Message d'erreur du champ, ou undefined s'il est valide */
const errorOn = (field: keyof typeof valid, value: string) => {
  const result = productSchema.safeParse({ ...valid, [field]: value });
  return result.success ? undefined : result.error.issues.find((issue) => issue.path[0] === field)?.message;
};

describe("formulaire produit (mêmes règles que l'API)", () => {
  it("accepte un produit valide, sans remise ni date de fin", () => {
    expect(productSchema.safeParse(valid).success).toBe(true);
  });

  it("exige une désignation non vide", () => {
    expect(errorOn("designation", "   ")).toBe("La désignation est requise.");
    expect(errorOn("designation", "a".repeat(256))).toBe("255 caractères maximum.");
  });

  it("exige un slug valide", () => {
    expect(errorOn("slug", "")).toBe("Le slug est requis.");
    expect(errorOn("slug", "Pas Valide")).toBe("Uniquement des minuscules sans accent, des chiffres et des tirets.");
    expect(errorOn("slug", " bougie-2 ")).toBeUndefined();
  });

  it("exige un prix en euros avec deux décimales au plus", () => {
    for (const price of ["12", "12,9", "12.90", " 0,05 "]) expect(errorOn("priceStandard", price)).toBeUndefined();
    for (const price of ["", "12,905", "-1", "12 €", "douze"]) {
      expect(errorOn("priceStandard", price)).toBe("Prix invalide (ex. : 12,90).");
    }
  });

  it("accepte une remise vide (pas de remise), sinon un prix valide", () => {
    expect(errorOn("priceDiscount", "")).toBeUndefined();
    expect(errorOn("priceDiscount", "9,90")).toBeUndefined();
    expect(errorOn("priceDiscount", "abc")).toBe("Prix invalide (ex. : 12,90).");
  });

  it("borne la longueur des textes", () => {
    expect(errorOn("metaTitle", "a".repeat(256))).toBe("255 caractères maximum.");
    expect(errorOn("longDescription", "a".repeat(20_001))).toBe("20 000 caractères maximum.");
  });

  it("la création ne demande que la désignation", () => {
    expect(productCreateSchema.safeParse({ designation: "Bougie" }).success).toBe(true);
    expect(productCreateSchema.safeParse({ designation: "" }).success).toBe(false);
  });
});
