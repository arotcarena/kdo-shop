import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import type { ProductCard } from "@/lib/api/types";

import { ProductCardItem } from "./ProductCardItem";

const product: ProductCard = {
  id: "1",
  slug: "bougie-vanille",
  designation: "Bougie vanille",
  shortDescription: "Douce et sucrée",
  price: { standard: 1290, discount: 990, discountExpiresAt: null },
  picture: { file: "dir_1/dir_1/dir_1/bougie.webp", alt: "" },
};

describe("ProductCardItem", () => {
  it("mène à la page du produit et affiche ses informations", () => {
    render(
      <ul>
        <ProductCardItem product={product} />
      </ul>,
    );
    const link = screen.getByRole("link");
    expect(link).toHaveAttribute("href", "/produit/bougie-vanille");
    expect(screen.getByRole("heading", { name: "Bougie vanille" })).toBeInTheDocument();
    expect(screen.getByText("Douce et sucrée")).toBeInTheDocument();
    expect(screen.getByText(/9,90/)).toBeInTheDocument();
    // Vignette 250 px (filtre product_card), pas la photo de 1200 px
    expect(screen.getByRole("img", { name: "Bougie vanille" }).getAttribute("src")).toContain("/media/cache/product_card/");
  });
});
