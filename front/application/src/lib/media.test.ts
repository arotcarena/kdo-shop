import { describe, expect, it } from "vitest";

import { API_URL } from "./api/client";
import { PICTURE_FILTERS, pictureUrl } from "./media";
import { categoryPath, productPath } from "./routes";

describe("pictureUrl", () => {
  const file = "dir_1/dir_4/dir_17/creme-k3x9a2bq.webp";

  it("pointe vers le fichier enregistré, servi par l'API", () => {
    expect(pictureUrl(file)).toBe(`${API_URL}/media/files/${file}`);
  });

  it("pointe vers le résultat d'un filtre", () => {
    expect(pictureUrl(file, "product_card")).toBe(`${API_URL}/media/cache/product_card/${file}`);
  });

  it("connaît les dimensions du filtre des cards (déclaré dans l'API)", () => {
    expect(PICTURE_FILTERS.product_card).toEqual({ width: 250, height: 250 });
  });
});

describe("routes", () => {
  it("construit les URLs des pages en français", () => {
    expect(categoryPath("bougies")).toBe("/categorie/bougies");
    expect(productPath("bougie-vanille")).toBe("/produit/bougie-vanille");
  });
});
