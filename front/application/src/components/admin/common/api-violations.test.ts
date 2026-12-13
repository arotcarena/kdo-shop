import { describe, expect, it, vi } from "vitest";

import { AdminApiError } from "@/lib/admin/api";

import { setApiErrors } from "./api-violations";
import { pictureUploadError } from "./picture-upload-error";

type Values = { slug: string; designation: string; categories: string };

describe("setApiErrors", () => {
  it("affiche chaque violation sous son champ", () => {
    const setError = vi.fn();
    const error = new AdminApiError(422, "Données invalides", [
      { field: "slug", message: "Ce slug est déjà utilisé." },
      { field: "designation", message: "Ce champ est obligatoire." },
    ]);
    setApiErrors<Values>(error, setError, "designation");
    expect(setError.mock.calls).toEqual([
      ["slug", { message: "Ce slug est déjà utilisé." }],
      ["designation", { message: "Ce champ est obligatoire." }],
    ]);
  });

  it("traduit le nom d'un champ de l'API vers celui du formulaire", () => {
    const setError = vi.fn();
    const error = new AdminApiError(422, "Données invalides", [{ field: "categoryIds", message: "Catégorie introuvable." }]);
    setApiErrors<Values>(error, setError, "designation", { categoryIds: "categories" });
    expect(setError).toHaveBeenCalledExactlyOnceWith("categories", { message: "Catégorie introuvable." });
  });

  it("affiche un message générique sous le champ modifié pour toute autre erreur", () => {
    for (const error of [new AdminApiError(500, "Erreur interne"), new TypeError("Failed to fetch")]) {
      const setError = vi.fn();
      setApiErrors<Values>(error, setError, "slug");
      expect(setError).toHaveBeenCalledExactlyOnceWith("slug", {
        message: "L'enregistrement a échoué. Veuillez réessayer.",
      });
    }
  });
});

describe("pictureUploadError", () => {
  it("reprend le message de l'API pour un fichier refusé", () => {
    const error = new AdminApiError(422, "Données invalides", [
      { field: "files", message: "« doc.pdf » n'est pas une image JPEG, PNG ou WebP." },
    ]);
    expect(pictureUploadError(error)).toBe("« doc.pdf » n'est pas une image JPEG, PNG ou WebP.");
    expect(pictureUploadError(new AdminApiError(422, "Données invalides"))).toBe("Données invalides");
  });

  it("donne un message générique sinon", () => {
    expect(pictureUploadError(new AdminApiError(500, "Erreur interne"))).toBe(
      "L'envoi de l'image a échoué. Veuillez réessayer.",
    );
    expect(pictureUploadError(new Error("réseau"))).toBe("L'envoi de l'image a échoué. Veuillez réessayer.");
  });
});
