import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { PriceTag } from "./PriceTag";

const text = (element: HTMLElement) => element.textContent!.replace(/\s/g, " ");

describe("PriceTag", () => {
  it("affiche le prix standard sans remise", () => {
    const { container } = render(<PriceTag price={{ standard: 1290, discount: null, discountExpiresAt: null }} />);
    expect(text(container)).toBe("12,90 €");
    expect(container.querySelector("s")).toBeNull();
  });

  it("affiche le prix remisé et barre le prix standard", () => {
    const { container } = render(
      <PriceTag price={{ standard: 1290, discount: 990, discountExpiresAt: "2030-01-01T00:00:00Z" }} />,
    );
    expect(text(container)).toContain("9,90 €");
    expect(text(container.querySelector("s")!)).toBe("12,90 €");
    expect(screen.getByText(/9,90/).tagName).not.toBe("S");
  });
});
