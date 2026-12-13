"use client";

import { type ReactNode, useEffect, useRef } from "react";

import { Button } from "./Button";
import { CloseIcon } from "./icons/CloseIcon";

type DrawerProps = {
  open: boolean;
  onClose: () => void;
  /** Titre affiché en haut du panneau (et nom accessible du dialog) */
  title: string;
  /** Contenu ajouté à gauche du titre (ex : bouton retour) */
  headerStart?: ReactNode;
  children: ReactNode;
};

/**
 * Panneau latéral gauche, basé sur l'élément natif <dialog> (showModal) :
 * le navigateur gère seul le fond (::backdrop), le piège du focus, la touche
 * Échap et l'affichage au-dessus de tout (top layer). Aucune librairie.
 * Animation en CSS uniquement (transform : géré par le GPU), voir globals.css.
 */
export function Drawer({ open, onClose, title, headerStart, children }: DrawerProps) {
  const dialogRef = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    const dialog = dialogRef.current;
    if (!dialog) return;
    if (open && !dialog.open) dialog.showModal();
    if (!open && dialog.open) dialog.close();
  }, [open]);

  return (
    <dialog
      ref={dialogRef}
      aria-label={title}
      className="drawer"
      // Échap ferme le dialog nativement : on synchronise l'état React
      onClose={onClose}
      // Un clic sur le fond a pour cible le <dialog> lui-même (le contenu le recouvre entièrement)
      onClick={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <div className="flex h-full flex-col">
        <div className="flex h-14 shrink-0 items-center gap-1 border-b border-neutral-200 px-2">
          {headerStart}
          <p className="flex-1 truncate px-2 font-semibold">{title}</p>
          <Button variant="ghost" iconOnly aria-label="Fermer" onClick={onClose}>
            <CloseIcon />
          </Button>
        </div>
        <div className="flex-1 overflow-y-auto">{children}</div>
      </div>
    </dialog>
  );
}
