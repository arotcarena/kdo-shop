import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";

import type { MenuNode } from "@/lib/catalog";

import { DesktopMenu } from "./DesktopMenu";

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
  render(<DesktopMenu tree={tree} />);
  const nav = screen.getByRole("navigation", { name: "Catégories" });
  // skipHover : avant un clic, userEvent déplace la souris en émettant un
  // `mouseout` sans `relatedTarget`, que React prend pour une sortie de la
  // fenêtre (onMouseLeave du menu). Un vrai navigateur renseigne la cible :
  // le survol est donc simulé explicitement (hover / unhover).
  return { user: userEvent.setup({ skipHover: true }), nav, menu: within(nav) };
}

describe("DesktopMenu", () => {
  it("affiche les catégories racines en liens vers leur page", () => {
    const { menu } = setup();
    expect(menu.getByRole("link", { name: "Maison" })).toHaveAttribute("href", "/categorie/maison");
    expect(menu.getByRole("link", { name: "Gastronomie" })).toHaveAttribute("href", "/categorie/gastronomie");
    expect(menu.queryByRole("link", { name: "Linge" })).not.toBeInTheDocument();
  });

  it("ouvre la barre des enfants au survol d'une racine, la ferme quand la souris sort", async () => {
    const { user, nav, menu } = setup();
    await user.hover(menu.getByRole("link", { name: "Maison" }));
    expect(menu.getByRole("link", { name: "Voir tout « Maison »" })).toBeInTheDocument();
    expect(menu.getByRole("button", { name: "Décoration" })).toBeInTheDocument();
    expect(menu.getByRole("link", { name: "Linge" })).toHaveAttribute("href", "/categorie/linge");

    await user.unhover(nav);
    expect(menu.queryByRole("link", { name: "Linge" })).not.toBeInTheDocument();
  });

  it("n'ouvre rien pour une racine sans enfant", async () => {
    const { user, menu } = setup();
    await user.hover(menu.getByRole("link", { name: "Maison" }));
    await user.hover(menu.getByRole("link", { name: "Gastronomie" }));
    expect(menu.queryByText(/Voir tout/)).not.toBeInTheDocument();
  });

  it("descend dans les sous-catégories au clic, puis remonte", async () => {
    const { user, menu } = setup();
    await user.hover(menu.getByRole("link", { name: "Maison" }));
    await user.click(menu.getByRole("button", { name: "Décoration" }));
    expect(menu.getByRole("link", { name: "Voir tout « Décoration »" })).toHaveAttribute(
      "href",
      "/categorie/décoration",
    );
    expect(menu.getByRole("link", { name: "Bougies" })).toBeInTheDocument();

    await user.click(menu.getByRole("button", { name: "Retour" }));
    expect(menu.getByRole("link", { name: "Voir tout « Maison »" })).toBeInTheDocument();
    expect(menu.queryByRole("button", { name: "Retour" })).not.toBeInTheDocument();
  });

  it("se ferme quand on suit un lien", async () => {
    const { user, menu } = setup();
    await user.hover(menu.getByRole("link", { name: "Maison" }));
    await user.click(menu.getByRole("link", { name: "Linge" }));
    expect(menu.queryByText(/Voir tout/)).not.toBeInTheDocument();
  });

  it("s'ouvre aussi au clavier (focus sur une racine)", async () => {
    const { user, menu } = setup();
    await user.tab();
    expect(menu.getByRole("link", { name: "Maison" })).toHaveFocus();
    expect(menu.getByRole("link", { name: "Voir tout « Maison »" })).toBeInTheDocument();
  });
});
