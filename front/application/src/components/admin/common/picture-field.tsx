"use client";

import { ImageIcon, PencilIcon, TrashIcon } from "lucide-react";
import { useRef, useState } from "react";

import { Attachment, AttachmentAction, AttachmentActions, AttachmentTrigger } from "@/components/admin/ui/attachment";
import { Spinner } from "@/components/admin/ui/spinner";
import type { AdminPicture } from "@/lib/admin/types";
import { cn } from "@/lib/admin/utils";
import { pictureUrl } from "@/lib/media";

import { ACCEPTED_PICTURE_TYPES, pictureUploadError } from "./picture-upload-error";

type PictureFieldProps = {
  label: string;
  picture: AdminPicture | null;
  /** Format produit par l'API : donne les proportions de l'aperçu */
  width: number;
  height: number;
  description?: string;
  /** Envoie le fichier choisi (remplace la photo actuelle) */
  onUpload: (file: File) => Promise<unknown>;
  /** Si présent (et qu'il y a une photo), affiche la corbeille */
  onDelete?: () => Promise<unknown>;
  className?: string;
};

/**
 * Une photo seule (repris de cbdsiv) : clic pour choisir un fichier, qui
 * remplace la photo actuelle ; corbeille pour la supprimer. Aperçu local
 * pendant l'envoi. Tout le traitement de l'image est fait par l'API.
 */
export function PictureField({
  label,
  picture,
  width,
  height,
  description,
  onUpload,
  onDelete,
  className,
}: PictureFieldProps) {
  const inputRef = useRef<HTMLInputElement>(null);
  const [previewUrl, setPreviewUrl] = useState<string | null>(null);
  const [isBusy, setIsBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const run = async (action: () => Promise<unknown>) => {
    setError(null);
    setIsBusy(true);
    try {
      await action();
    } catch (error) {
      setError(pictureUploadError(error));
    } finally {
      setIsBusy(false);
    }
  };

  const handleFileChange = async (event: React.ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    event.target.value = "";
    if (!file) return;

    const objectUrl = URL.createObjectURL(file);
    setPreviewUrl(objectUrl);
    await run(() => onUpload(file));
    URL.revokeObjectURL(objectUrl);
    setPreviewUrl(null);
  };

  const imageUrl = previewUrl ?? (picture ? pictureUrl(picture.file) : null);
  const state = isBusy ? "uploading" : error ? "error" : imageUrl ? "done" : "idle";

  return (
    <div className={cn("flex w-full max-w-md flex-col gap-3 rounded-xl border border-border p-4", className)}>
      <div className="flex flex-col gap-1">
        <span className="text-sm font-medium">{label}</span>
        {description && <span className="text-xs text-muted-foreground">{description}</span>}
      </div>

      <Attachment state={state} className="w-full" style={{ aspectRatio: `${width} / ${height}` }}>
        {imageUrl ? (
          // eslint-disable-next-line @next/next/no-img-element -- photo déjà optimisée par l'API (ou aperçu local)
          <img src={imageUrl} alt={picture?.alt || label} className="size-full object-cover" />
        ) : (
          <div className="flex size-full flex-col items-center justify-center gap-2 text-muted-foreground">
            <ImageIcon className="size-6" />
            <span className="text-xs">Aucune photo</span>
          </div>
        )}

        {isBusy && (
          <div className="absolute inset-0 flex items-center justify-center bg-background/70">
            <Spinner className="size-6" />
          </div>
        )}

        <div className="absolute top-1.5 right-1.5 flex items-center justify-center rounded-xl bg-background/30 p-3">
          <PencilIcon className="size-4.5 opacity-70" />
        </div>

        {picture && onDelete && (
          <AttachmentActions className="top-1.5 left-1.5">
            <AttachmentAction
              variant="destructive"
              onClick={() => run(onDelete)}
              disabled={isBusy}
              aria-label={`Supprimer la photo : ${label}`}
            >
              <TrashIcon />
            </AttachmentAction>
          </AttachmentActions>
        )}

        <div className="absolute inset-x-0 bottom-0 bg-background/30 px-2.5 py-2 text-center text-xs leading-[1.2] font-light italic">
          {picture ? "Cliquez pour remplacer" : "Cliquez pour ajouter"}
        </div>

        <AttachmentTrigger
          onClick={() => inputRef.current?.click()}
          disabled={isBusy}
          aria-label={`${picture ? "Remplacer" : "Ajouter"} la photo : ${label}`}
        />
      </Attachment>

      <input ref={inputRef} type="file" accept={ACCEPTED_PICTURE_TYPES} className="hidden" onChange={handleFileChange} />

      {error && <p className="text-sm text-destructive">{error}</p>}
    </div>
  );
}
