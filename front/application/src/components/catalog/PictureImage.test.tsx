import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { pictureUrl } from "@/lib/media";

import { PictureImage } from "./PictureImage";

const picture = { file: "dir_1/dir_1/dir_1/bougie-k3x9a2bq.webp", alt: "Bougie allumée" };

describe("PictureImage", () => {
  it("affiche la photo, au format demandé, avec ses dimensions réservées", () => {
    render(<PictureImage picture={picture} filter="product_card" width={250} height={250} fallbackAlt="Bougie" />);
    const img = screen.getByRole("img", { name: "Bougie allumée" });
    expect(img).toHaveAttribute("src", pictureUrl(picture.file, "product_card"));
    expect(img).toHaveAttribute("width", "250");
    expect(img).toHaveAttribute("height", "250");
    expect(img).toHaveAttribute("loading", "lazy");
  });

  it("utilise la désignation quand la photo n'a pas de texte alternatif", () => {
    render(<PictureImage picture={{ ...picture, alt: "" }} width={1200} height={1200} fallbackAlt="Bougie vanille" />);
    expect(screen.getByRole("img", { name: "Bougie vanille" })).toHaveAttribute("src", pictureUrl(picture.file));
  });

  it("charge en priorité la photo principale de la page", () => {
    render(<PictureImage picture={picture} width={1200} height={1200} fallbackAlt="Bougie" priority />);
    const img = screen.getByRole("img");
    expect(img).toHaveAttribute("loading", "eager");
    expect(img).toHaveAttribute("fetchpriority", "high");
  });

  it("n'affiche aucune image sans photo (rien à télécharger)", () => {
    const { container } = render(<PictureImage picture={null} width={250} height={250} fallbackAlt="Bougie" />);
    expect(screen.queryByRole("img")).not.toBeInTheDocument();
    expect(container.firstElementChild).toHaveAttribute("aria-hidden");
  });
});
