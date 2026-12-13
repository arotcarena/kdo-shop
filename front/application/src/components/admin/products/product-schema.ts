import { z } from "zod";

import { PRICE_PATTERN, SLUG_MESSAGE, SLUG_PATTERN } from "@/lib/admin/form-values";

const PRICE_MESSAGE = "Prix invalide (ex. : 12,90).";

/** Mêmes règles que l'API (qui revalide tout) : l'erreur s'affiche sans aller-retour */
export const productSchema = z.object({
  designation: z.string().trim().min(1, "La désignation est requise.").max(255, "255 caractères maximum."),
  slug: z.string().trim().min(1, "Le slug est requis.").max(255, "255 caractères maximum.").regex(SLUG_PATTERN, SLUG_MESSAGE),
  shortDescription: z.string().max(20_000, "20 000 caractères maximum."),
  longDescription: z.string().max(20_000, "20 000 caractères maximum."),
  metaTitle: z.string().max(255, "255 caractères maximum."),
  metaDescription: z.string().max(20_000, "20 000 caractères maximum."),
  priceStandard: z.string().trim().regex(PRICE_PATTERN, PRICE_MESSAGE),
  /** Vide = pas de remise */
  priceDiscount: z.union([z.literal(""), z.string().trim().regex(PRICE_PATTERN, PRICE_MESSAGE)]),
  /** Vide = remise sans date de fin */
  priceDiscountExpiresAt: z.string(),
});

export type ProductFormValues = z.infer<typeof productSchema>;

/** La création ne demande que la désignation : le reste se remplit sur la page d'édition */
export const productCreateSchema = productSchema.pick({ designation: true });

export type ProductCreateFormValues = z.infer<typeof productCreateSchema>;
