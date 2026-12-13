"use client";

import { ChevronLeftIcon, ChevronRightIcon, PlusIcon, StarIcon, TrashIcon } from "lucide-react";
import { useRef, useState } from "react";

import { Attachment, AttachmentAction, AttachmentActions, AttachmentTrigger } from "@/components/admin/ui/attachment";
import { Spinner } from "@/components/admin/ui/spinner";
import type { AdminPicture } from "@/lib/admin/types";
import { cn } from "@/lib/admin/utils";
import { pictureUrl } from "@/lib/media";

import { ACCEPTED_PICTURE_TYPES, pictureUploadError } from "./picture-upload-error";

type MultiPictureFieldProps = {
  label: string;
  /** Triées par position (la 1re est la photo principale) */
  pictures: AdminPicture[];
  description?: string;
  /** Envoie les fichiers choisis (ajoutés à la suite, dans cet ordre) */
  onAdd: (files: File[]) => Promise<unknown>;
  /** Enregistre un nouvel ordre (toutes les photos) */
  onReorder: (pictureIds: string[]) => Promise<unknown>;
  onDelete: (picture: AdminPicture) => Promise<unknown>;
  className?: string;
};

/**
 * Plusieurs photos ordonnées (repris de cbdsiv) : tuile « + » pour en ajouter
 * plusieurs d'un coup, clic sur une photo pour en faire la photo principale
 * (position 1, affichée sur la card), flèches pour changer l'ordre,
 * corbeille pour supprimer. Les vignettes utilisent le filtre product_card
 * (250 px) et non la photo de 1200 px.
 */
export function MultiPictureField({
  label,
  pictures,
  description,
  onAdd,
  onReorder,
  onDelete,
  className,
}: MultiPictureFieldProps) {
  const inputRef = useRef<HTMLInputElement>(null);
  /** Aperçus locaux des fichiers en cours d'envoi */
  const [pending, setPending] = useState<string[]>([]);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const isBusy = pending.length > 0 || busyId !== null;

  const run = async (id: string, action: () => Promise<unknown>) => {
    setError(null);
    setBusyId(id);
    try {
      await action();
    } catch (error) {
      setError(pictureUploadError(error));
    } finally {
      setBusyId(null);
    }
  };

  const handleFilesChange = async (event: React.ChangeEvent<HTMLInputElement>) => {
    const files = Array.from(event.target.files ?? []);
    event.target.value = "";
    if (files.length === 0) return;

    setError(null);
    const previews = files.map((file) => URL.createObjectURL(file));
    setPending(previews);
    try {
      // Un seul envoi pour tous les fichiers : l'API les traite en parallèle
      await onAdd(files);
    } catch (error) {
      setError(pictureUploadError(error));
    } finally {
      previews.forEach((url) => URL.revokeObjectURL(url));
      setPending([]);
    }
  };

  /** Déplace la photo d'index `from` à l'index `to` */
  const move = (from: number, to: number) => {
    const ids = pictures.map((picture) => picture.id);
    const [id] = ids.splice(from, 1);
    ids.splice(to, 0, id);
    return run(id, () => onReorder(ids));
  };

  return (
    <div className={cn("flex flex-col gap-2 rounded-lg border p-3", className)}>
      <div className="mb-2 flex flex-col gap-1">
        <span className="text-sm font-medium">
          {label}
          <span className="ms-2 text-sm text-muted-foreground">{pictures.length}</span>
        </span>
        {description && <span className="text-xs text-muted-foreground">{description}</span>}
      </div>

      <ul className="flex flex-wrap gap-3">
        <li>
          <Attachment state={pending.length > 0 ? "uploading" : "idle"} className="aspect-square w-37">
            <div className="absolute inset-0 flex items-center justify-center">
              {pending.length > 0 ? (
                <Spinner className="size-6" />
              ) : (
                <PlusIcon className="size-6 text-muted-foreground" />
              )}
            </div>
            <AttachmentTrigger
              onClick={() => inputRef.current?.click()}
              disabled={isBusy}
              aria-label="Ajouter des photos"
            />
          </Attachment>
          <input
            ref={inputRef}
            type="file"
            accept={ACCEPTED_PICTURE_TYPES}
            multiple
            className="hidden"
            onChange={handleFilesChange}
          />
        </li>

        {pictures.map((picture, index) => {
          const isMain = index === 0;
          return (
            <li key={picture.id}>
              <Attachment
                state={busyId === picture.id ? "uploading" : "done"}
                className={cn("aspect-square w-37", isMain && "outline-4 outline-stone-800")}
                title={`${picture.name} — ${Math.round(picture.size / 1000)} Ko`}
              >
                {/* eslint-disable-next-line @next/next/no-img-element -- vignette déjà optimisée par l'API */}
                <img
                  src={pictureUrl(picture.file, "product_card")}
                  alt={picture.alt || picture.name}
                  className="size-full object-cover"
                />

                {busyId === picture.id && (
                  <div className="absolute inset-0 flex items-center justify-center bg-background/70">
                    <Spinner className="size-6" />
                  </div>
                )}

                {isMain && (
                  <span className="absolute bottom-1.5 left-1.5 z-20 inline-flex items-center gap-1 rounded-md bg-stone-800 px-1.5 py-0.5 text-[0.7rem] text-background">
                    <StarIcon className="size-3" />
                    Principale
                  </span>
                )}

                <AttachmentActions className="top-1 right-1">
                  <AttachmentAction
                    variant="destructive"
                    onClick={() => run(picture.id, () => onDelete(picture))}
                    disabled={isBusy}
                    aria-label={`Supprimer la photo ${index + 1}`}
                  >
                    <TrashIcon />
                  </AttachmentAction>
                </AttachmentActions>

                {pictures.length > 1 && (
                  <AttachmentActions className="right-1 bottom-1">
                    <AttachmentAction
                      onClick={() => move(index, index - 1)}
                      disabled={isBusy || index === 0}
                      aria-label={`Avancer la photo ${index + 1}`}
                    >
                      <ChevronLeftIcon />
                    </AttachmentAction>
                    <AttachmentAction
                      onClick={() => move(index, index + 1)}
                      disabled={isBusy || index === pictures.length - 1}
                      aria-label={`Reculer la photo ${index + 1}`}
                    >
                      <ChevronRightIcon />
                    </AttachmentAction>
                  </AttachmentActions>
                )}

                {!isMain && (
                  <AttachmentTrigger
                    onClick={() => move(index, 0)}
                    disabled={isBusy}
                    aria-label={`Faire de la photo ${index + 1} la photo principale`}
                  />
                )}
              </Attachment>
            </li>
          );
        })}

        {pending.map((url) => (
          <li key={url}>
            <Attachment state="uploading" className="aspect-square w-37">
              {/* eslint-disable-next-line @next/next/no-img-element -- aperçu local avant envoi */}
              <img src={url} alt="" className="size-full object-cover opacity-60" />
              <div className="absolute inset-0 flex items-center justify-center">
                <Spinner className="size-6" />
              </div>
            </Attachment>
          </li>
        ))}
      </ul>

      {pictures.length > 1 && (
        <p className="mt-auto pt-2 text-sm text-muted-foreground">
          Cliquez sur une photo pour en faire la photo principale (affichée sur la card du produit).
        </p>
      )}
      {error && <p className="text-sm text-destructive">{error}</p>}
    </div>
  );
}
