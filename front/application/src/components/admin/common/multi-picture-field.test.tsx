import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";

import type { AdminPicture } from "@/lib/admin/types";

import { MultiPictureField } from "./multi-picture-field";

const picture = (id: string, position: number): AdminPicture => ({
  id,
  position,
  name: `${id}.jpg`,
  alt: "",
  file: `dir_1/dir_1/dir_1/${id}.webp`,
  size: 42_000,
});

function setup() {
  const pictures = [picture("a", 1), picture("b", 2), picture("c", 3)];
  const handlers = {
    onAdd: vi.fn(() => Promise.resolve()),
    onReorder: vi.fn(() => Promise.resolve()),
    onDelete: vi.fn(() => Promise.resolve()),
  };
  render(<MultiPictureField label="Photos" pictures={pictures} {...handlers} />);
  return { user: userEvent.setup(), pictures, ...handlers };
}

describe("MultiPictureField", () => {
  it("affiche les vignettes (filtre product_card) dans l'ordre, la première comme photo principale", () => {
    setup();
    const images = screen.getAllByRole("img");
    expect(images.map((img) => img.getAttribute("src"))).toEqual([
      expect.stringMatching(/\/media\/cache\/product_card\/dir_1\/dir_1\/dir_1\/a\.webp$/),
      expect.stringMatching(/b\.webp$/),
      expect.stringMatching(/c\.webp$/),
    ]);
    expect(screen.getByText("Principale")).toBeInTheDocument();
  });

  it("fait d'une photo la photo principale en la plaçant en premier", async () => {
    const { user, onReorder } = setup();
    await user.click(screen.getByRole("button", { name: "Faire de la photo 3 la photo principale" }));
    expect(onReorder).toHaveBeenCalledExactlyOnceWith(["c", "a", "b"]);
  });

  it("déplace une photo d'un rang avec les flèches", async () => {
    const { user, onReorder } = setup();
    await user.click(screen.getByRole("button", { name: "Reculer la photo 1" }));
    expect(onReorder).toHaveBeenCalledExactlyOnceWith(["b", "a", "c"]);
  });

  it("supprime la photo choisie", async () => {
    const { user, onDelete, pictures } = setup();
    await user.click(screen.getByRole("button", { name: "Supprimer la photo 2" }));
    expect(onDelete).toHaveBeenCalledExactlyOnceWith(pictures[1]);
  });

  it("affiche le message de l'API quand un envoi est refusé", async () => {
    const { user, onAdd } = setup();
    const { AdminApiError } = await import("@/lib/admin/api");
    onAdd.mockRejectedValueOnce(
      new AdminApiError(422, "Données invalides", [
        { field: "files", message: "« doc.pdf » n'est pas une image JPEG, PNG ou WebP." },
      ]),
    );
    const input = document.querySelector<HTMLInputElement>('input[type="file"]')!;
    await user.upload(input, new File(["%PDF"], "doc.pdf", { type: "image/png" }));
    expect(await screen.findByText("« doc.pdf » n'est pas une image JPEG, PNG ou WebP.")).toBeInTheDocument();
  });
});
