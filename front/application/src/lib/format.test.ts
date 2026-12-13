import { describe, expect, it } from "vitest";

import { formatPrice } from "./format";

/** Intl sépare par des espaces insécables : on les normalise pour comparer */
const normalized = (text: string) => text.replace(/\s/g, " ");

describe("formatPrice", () => {
  it("affiche des centimes en euros, à la française", () => {
    expect(normalized(formatPrice(1290))).toBe("12,90 €");
    expect(normalized(formatPrice(5))).toBe("0,05 €");
    expect(normalized(formatPrice(0))).toBe("0,00 €");
    expect(normalized(formatPrice(123_456))).toBe("1 234,56 €");
  });
});
