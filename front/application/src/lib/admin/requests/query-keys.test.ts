import { describe, expect, it } from "vitest";

import { adminKeys, listQueryString } from "./query-keys";

describe("listQueryString", () => {
  it("transmet la page, la taille et la recherche", () => {
    expect(listQueryString({ page: 2, itemsPerPage: 24, search: "bougie parfumée" })).toBe(
      "page=2&itemsPerPage=24&search=bougie+parfum%C3%A9e",
    );
  });

  it("omet une recherche vide", () => {
    expect(listQueryString({ page: 1, itemsPerPage: 24, search: "" })).toBe("page=1&itemsPerPage=24");
  });
});

describe("adminKeys", () => {
  it("range chaque clé sous celle de son entité (invalidations en cascade)", () => {
    const params = { page: 1, itemsPerPage: 24, search: "" };
    expect(adminKeys.productList(params).slice(0, 2)).toEqual(adminKeys.products);
    expect(adminKeys.product("1").slice(0, 2)).toEqual(adminKeys.products);
    expect(adminKeys.categoryList(params).slice(0, 2)).toEqual(adminKeys.categories);
    expect(adminKeys.category("1").slice(0, 2)).toEqual(adminKeys.categories);
    expect(adminKeys.categoryOptions.slice(0, 2)).toEqual(adminKeys.categories);
  });
});
