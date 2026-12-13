import { describe, expect, it } from "vitest";

import {
  PRICE_PATTERN,
  SLUG_PATTERN,
  centsToInput,
  inputToCents,
  isoToLocalInput,
  localInputToIso,
} from "./form-values";

describe("prix : saisie en euros ↔ centimes de l'API", () => {
  it("convertit une saisie en centimes, sans erreur d'arrondi des flottants", () => {
    expect(inputToCents("12,90")).toBe(1290);
    expect(inputToCents("12.9")).toBe(1290);
    expect(inputToCents("12")).toBe(1200);
    // 0.29 * 100 = 28.999999999999996 en virgule flottante
    expect(inputToCents("0,29")).toBe(29);
    expect(inputToCents(" 1,05 ")).toBe(105);
  });

  it("affiche les centimes en euros, et rien pour une valeur absente", () => {
    expect(centsToInput(1290)).toBe("12,90");
    expect(centsToInput(5)).toBe("0,05");
    expect(centsToInput(null)).toBe("");
  });

  it("retrouve la même saisie après un aller-retour", () => {
    for (const cents of [0, 1, 29, 990, 1290, 99_999]) {
      expect(inputToCents(centsToInput(cents))).toBe(cents);
    }
  });

  it("n'accepte que deux décimales au plus", () => {
    expect(PRICE_PATTERN.test("12,90")).toBe(true);
    expect(PRICE_PATTERN.test("12,905")).toBe(false);
    expect(PRICE_PATTERN.test("12 €")).toBe(false);
  });
});

describe("date de fin de remise : ISO (UTC) ↔ champ datetime-local", () => {
  it("affiche l'heure locale au format du champ, et rien sans date", () => {
    expect(isoToLocalInput(null)).toBe("");
    expect(isoToLocalInput("2030-06-01T12:00:00Z")).toMatch(/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$/);
  });

  it("retrouve la même date après un aller-retour", () => {
    const iso = "2030-06-01T12:30:00.000Z";
    expect(localInputToIso(isoToLocalInput(iso))).toBe(iso);
  });

  it("un champ vide signifie « sans date de fin »", () => {
    expect(localInputToIso("")).toBeNull();
  });
});

describe("slug", () => {
  it("accepte les mêmes slugs que l'API", () => {
    for (const slug of ["bougie", "bougie-parfumee-2", "a1"]) expect(SLUG_PATTERN.test(slug)).toBe(true);
    for (const slug of ["", "-a", "a-", "a--b", "Bougie", "bougie parfumée", "a_b"]) {
      expect(SLUG_PATTERN.test(slug)).toBe(false);
    }
  });
});
