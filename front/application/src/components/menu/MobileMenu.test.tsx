import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";

import type { MenuNode } from "@/lib/catalog";

import { MobileMenu } from "./MobileMenu";

const node = (designation: string, children: MenuNode[] = []): MenuNode => ({
  slug: designation.toLowerCase(),
  designation,
  children,
});

const tree = [
  node("Maison", [node("Décoration", [node("Bougies"), node("Vases")]), node("Linge")]),
  node("Gastronomie"),
];

function setup() {
  render(<MobileMenu tree={tree} />);
  return { user: userEvent.setup(), drawer: () => screen.getByRole("dialog", { hidden: true }) };
}

const isOpen = (dialog: HTMLElement) => dialog.hasAttribute("open");

describe("MobileMenu", () => {
  it("ouvre le drawer sur les catégories racines", async () => {
    const { user, drawer } = setup();
    expect(isOpen(drawer())).toBe(false);

    await user.click(screen.getByRole("button", { name: "Ouvrir le menu" }));
    expect(isOpen(drawer())).toBe(true);
    expect(drawer()).toHaveAccessibleName("Catégories");
    const nav = within(drawer()).getByRole("navigation", { name: "Catégories" });
    // Une catégorie avec enfants est un bouton, sans enfant un lien direct
    expect(within(nav).getByRole("button", { name: "Maison" })).toBeInTheDocument();
    expect(within(nav).getByRole("link", { name: "Gastronomie" })).toHaveAttribute("href", "/categorie/gastronomie");
  });

  it("descend dans les sous-catégories puis remonte", async () => {
    const { user, drawer } = setup();
    await user.click(screen.getByRole("button", { name: "Ouvrir le menu" }));
    const panel = within(drawer());

    await user.click(panel.getByRole("button", { name: "Maison" }));
    expect(drawer()).toHaveAccessibleName("Maison");
    expect(panel.getByRole("link", { name: "Voir tout « Maison »" })).toHaveAttribute("href", "/categorie/maison");
    expect(panel.getByRole("link", { name: "Linge" })).toBeInTheDocument();

    await user.click(panel.getByRole("button", { name: "Décoration" }));
    expect(panel.getByRole("link", { name: "Bougies" })).toHaveAttribute("href", "/categorie/bougies");
    expect(panel.queryByRole("link", { name: "Linge" })).not.toBeInTheDocument();

    await user.click(panel.getByRole("button", { name: "Retour" }));
    await user.click(panel.getByRole("button", { name: "Retour" }));
    expect(drawer()).toHaveAccessibleName("Catégories");
    expect(panel.queryByRole("button", { name: "Retour" })).not.toBeInTheDocument();
  });

  it("se ferme quand on suit un lien, puis se rouvre sur les racines", async () => {
    const { user, drawer } = setup();
    await user.click(screen.getByRole("button", { name: "Ouvrir le menu" }));
    const panel = within(drawer());
    await user.click(panel.getByRole("button", { name: "Maison" }));
    await user.click(panel.getByRole("link", { name: "Linge" }));
    expect(isOpen(drawer())).toBe(false);

    await user.click(screen.getByRole("button", { name: "Ouvrir le menu", hidden: true }));
    expect(drawer()).toHaveAccessibleName("Catégories");
  });

  it("se ferme avec le bouton Fermer ou un clic sur le fond", async () => {
    const { user, drawer } = setup();
    await user.click(screen.getByRole("button", { name: "Ouvrir le menu" }));
    await user.click(within(drawer()).getByRole("button", { name: "Fermer" }));
    expect(isOpen(drawer())).toBe(false);

    await user.click(screen.getByRole("button", { name: "Ouvrir le menu", hidden: true }));
    // Le fond (::backdrop) : le clic a pour cible le <dialog> lui-même
    await user.click(drawer());
    expect(isOpen(drawer())).toBe(false);
  });
});
