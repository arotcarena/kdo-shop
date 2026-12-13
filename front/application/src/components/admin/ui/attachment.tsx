import * as React from "react"
import { mergeProps } from "@base-ui/react/merge-props"
import { useRender } from "@base-ui/react/use-render"

import { cn } from "@/lib/admin/utils"

/**
 * Tuile d'un fichier joint (repris de cbdsiv) : bordure, état (en cours
 * d'envoi, erreur, terminé) et zone cliquable sur toute la tuile.
 */
function Attachment({
  className,
  state = "done",
  ...props
}: React.ComponentProps<"div"> & {
  state?: "idle" | "uploading" | "error" | "done"
}) {
  return (
    <div
      data-slot="attachment"
      data-state={state}
      className={cn(
        "group/attachment relative flex shrink-0 overflow-hidden rounded-xl border bg-card text-card-foreground transition-colors focus-within:ring-1 focus-within:ring-ring/50 has-[>button]:hover:bg-muted/50 data-[state=error]:border-destructive/30 data-[state=idle]:border-dashed",
        className,
      )}
      {...props}
    />
  )
}

/** Actions posées sur la tuile (au-dessus du déclencheur) */
function AttachmentActions({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div data-slot="attachment-actions" className={cn("absolute z-20 flex items-center gap-1", className)} {...props} />
  )
}

/** Petit bouton d'action rond sur une tuile */
function AttachmentAction({
  className,
  variant = "default",
  type = "button",
  ...props
}: React.ComponentProps<"button"> & { variant?: "default" | "destructive" }) {
  return (
    <button
      data-slot="attachment-action"
      type={type}
      className={cn(
        "inline-flex size-8 cursor-pointer items-center justify-center rounded-lg bg-background/80 text-foreground shadow-sm backdrop-blur-sm transition-colors outline-none hover:bg-background focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-40 [&_svg]:size-4",
        variant === "destructive" && "text-destructive",
        className,
      )}
      {...props}
    />
  )
}

/** Déclencheur invisible qui couvre toute la tuile (ouvre le sélecteur de fichiers…) */
function AttachmentTrigger({ className, render, type, ...props }: useRender.ComponentProps<"button">) {
  return useRender({
    defaultTagName: "button",
    props: mergeProps<"button">(
      {
        type: render ? type : (type ?? "button"),
        className: cn("absolute inset-0 z-10 cursor-pointer outline-none disabled:cursor-default", className),
      },
      props,
    ),
    render,
    state: { slot: "attachment-trigger" },
  })
}

export { Attachment, AttachmentAction, AttachmentActions, AttachmentTrigger }
