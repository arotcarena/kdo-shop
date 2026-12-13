// Tests de composants : matchers DOM (toBeInTheDocument, toHaveAttribute…)
// et démontage automatique après chaque test (isolation)
import "@testing-library/jest-dom/vitest";

import { cleanup } from "@testing-library/react";
import { afterEach } from "vitest";

afterEach(() => {
  cleanup();
});

// jsdom n'implémente pas les URLs d'objets (aperçus locaux des fichiers choisis)
URL.createObjectURL = (object: Blob | MediaSource) =>
  `blob:test/${object instanceof File ? object.name : "blob"}`;
URL.revokeObjectURL = () => {};

// jsdom n'implémente pas <dialog>.showModal() / close() (Drawer du site) :
// le strict nécessaire, ouverture par l'attribut `open` et événement `close`
HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
  this.setAttribute("open", "");
};
HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) {
  if (!this.hasAttribute("open")) return;
  this.removeAttribute("open");
  this.dispatchEvent(new Event("close"));
};
