import { describe, expect, it } from "vitest";

import { getPaginationRange } from "./pagination";

describe("getPaginationRange", () => {
  it("affiche toutes les pages quand il y en a 5 au plus", () => {
    expect(getPaginationRange(1, 1)).toEqual([1]);
    expect(getPaginationRange(3, 5)).toEqual([1, 2, 3, 4, 5]);
  });

  it("au début : les premières pages puis la dernière", () => {
    expect(getPaginationRange(1, 20)).toEqual([1, 2, 3, "ellipsis", 20]);
    expect(getPaginationRange(3, 20)).toEqual([1, 2, 3, "ellipsis", 20]);
  });

  it("au milieu : la page et ses voisines, entre la première et la dernière", () => {
    expect(getPaginationRange(10, 20)).toEqual([1, "ellipsis", 9, 10, 11, "ellipsis", 20]);
    expect(getPaginationRange(4, 20)).toEqual([1, "ellipsis", 3, 4, 5, "ellipsis", 20]);
  });

  it("à la fin : la première puis les dernières pages", () => {
    expect(getPaginationRange(18, 20)).toEqual([1, "ellipsis", 18, 19, 20]);
    expect(getPaginationRange(20, 20)).toEqual([1, "ellipsis", 18, 19, 20]);
  });

  it("contient toujours la page courante, la première et la dernière", () => {
    for (let page = 1; page <= 12; page++) {
      const range = getPaginationRange(page, 12);
      expect(range).toContain(page);
      expect(range[0]).toBe(1);
      expect(range.at(-1)).toBe(12);
    }
  });
});
