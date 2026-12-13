import { z } from "zod";

import { SLUG_MESSAGE, SLUG_PATTERN } from "@/lib/admin/form-values";

/** Valeur du select « parent » pour une catégorie racine (Base UI n'accepte pas "" comme choix) */
export const ROOT_VALUE = "__root__";

export const categorySchema = z.object({
  designation: z.string().trim().min(1, "La désignation est requise.").max(255, "255 caractères maximum."),
  slug: z.string().trim().min(1, "Le slug est requis.").max(255, "255 caractères maximum.").regex(SLUG_PATTERN, SLUG_MESSAGE),
  parentId: z.string(),
  shortDescription: z.string().max(20_000, "20 000 caractères maximum."),
  longDescription: z.string().max(20_000, "20 000 caractères maximum."),
  metaTitle: z.string().max(255, "255 caractères maximum."),
  metaDescription: z.string().max(20_000, "20 000 caractères maximum."),
});

export type CategoryFormValues = z.infer<typeof categorySchema>;

export const categoryCreateSchema = categorySchema.pick({ designation: true, parentId: true });

export type CategoryCreateFormValues = z.infer<typeof categoryCreateSchema>;
