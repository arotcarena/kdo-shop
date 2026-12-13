import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Page, ProductCard } from "@/lib/api/types";
import { mockApi } from "@/test/api";

import { LoadMoreProducts } from "./LoadMoreProducts";

const card = (n: number): ProductCard => ({
  id: String(n),
  slug: `bougie-${n}`,
  designation: `Bougie ${n}`,
  shortDescription: "",
  price: { standard: 1000, discount: null, discountExpiresAt: null },
  picture: null,
});

const page = (numbers: number[], nextCursor: string | null): Page<ProductCard> => ({
  items: numbers.map(card),
  nextCursor,
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

/** Rendu avec une clé propre au test : le QueryClient du site est un singleton */
function setup(slug: string) {
  render(<LoadMoreProducts categorySlug={slug} cursor="c1" />);
  return userEvent.setup();
}

const products = () => screen.queryAllByRole("heading").map((heading) => heading.textContent);

describe("LoadMoreProducts", () => {
  it("n'appelle l'API qu'au clic sur « Voir plus »", async () => {
    const calls = mockApi(() => Response.json(page([4, 5, 6], "c2")));
    const user = setup("attente");
    expect(products()).toEqual([]);
    expect(calls).toEqual([]);

    await user.click(screen.getByRole("button", { name: "Voir plus" }));
    expect(await screen.findByRole("heading", { name: "Bougie 4" })).toBeInTheDocument();
    expect(calls.map((c) => c.path)).toEqual(["/categories/attente/products?after=c1"]);
  });

  it("charge les pages suivantes jusqu'à la dernière, puis retire le bouton", async () => {
    const calls = mockApi(({ path }) =>
      path.endsWith("after=c1") ? Response.json(page([4, 5], "c2")) : Response.json(page([6], null)),
    );
    const user = setup("pages");

    await user.click(screen.getByRole("button", { name: "Voir plus" }));
    await screen.findByRole("heading", { name: "Bougie 5" });
    await user.click(screen.getByRole("button", { name: "Voir plus" }));
    await screen.findByRole("heading", { name: "Bougie 6" });

    expect(products()).toEqual(["Bougie 4", "Bougie 5", "Bougie 6"]);
    expect(calls.map((c) => c.path)).toEqual([
      "/categories/pages/products?after=c1",
      "/categories/pages/products?after=c2",
    ]);
    expect(screen.queryByRole("button", { name: "Voir plus" })).not.toBeInTheDocument();
    const list = screen.getByRole("list");
    expect(within(list).getAllByRole("link").map((a) => a.getAttribute("href"))).toEqual([
      "/produit/bougie-4",
      "/produit/bougie-5",
      "/produit/bougie-6",
    ]);
  });

  it("affiche une erreur après les nouveaux essais, et permet de réessayer", async () => {
    // TanStack réessaie 3 fois (1 s, 2 s, 4 s) avant d'abandonner
    vi.useFakeTimers({ shouldAdvanceTime: true });
    let fail = true;
    const calls = mockApi(() => (fail ? new Response(null, { status: 500 }) : Response.json(page([4], null))));
    render(<LoadMoreProducts categorySlug="erreur" cursor="c1" />);
    const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });

    await user.click(screen.getByRole("button", { name: "Voir plus" }));
    await vi.advanceTimersByTimeAsync(10_000);
    expect(await screen.findByText("Le chargement a échoué, réessayez.")).toBeInTheDocument();
    expect(calls).toHaveLength(4);

    fail = false;
    await user.click(screen.getByRole("button", { name: "Voir plus" }));
    expect(await screen.findByRole("heading", { name: "Bougie 4" })).toBeInTheDocument();
    expect(screen.queryByText("Le chargement a échoué, réessayez.")).not.toBeInTheDocument();
  });
});
