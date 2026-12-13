"use client";

import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";

import { setApiErrors } from "@/components/admin/common/api-violations";
import { FormFieldWithValidation } from "@/components/admin/common/form-field-with-validation";
import { centsToInput, inputToCents, isoToLocalInput, localInputToIso } from "@/lib/admin/form-values";
import { useUpdateProduct } from "@/lib/admin/requests/mutations/products";
import type { AdminProduct, ProductPatch } from "@/lib/admin/types";

import { ProductCategoriesField } from "./product-categories-field";
import { ProductPicturesField } from "./product-pictures-field";
import { type ProductFormValues, productSchema } from "./product-schema";

type FieldName = keyof ProductFormValues;

/** Valeurs du formulaire à partir du produit renvoyé par l'API */
function toFormValues(product: AdminProduct): ProductFormValues {
  return {
    designation: product.designation,
    slug: product.slug,
    shortDescription: product.shortDescription,
    longDescription: product.longDescription,
    metaTitle: product.metaTitle,
    metaDescription: product.metaDescription,
    priceStandard: centsToInput(product.price.standard),
    priceDiscount: centsToInput(product.price.discount),
    priceDiscountExpiresAt: isoToLocalInput(product.price.discountExpiresAt),
  };
}

/** Champ du formulaire → contenu du PATCH envoyé à l'API */
function toPatch(name: FieldName, value: string): ProductPatch {
  switch (name) {
    case "priceStandard":
      return { priceStandard: inputToCents(value) };
    case "priceDiscount":
      return { priceDiscount: value.trim() === "" ? null : inputToCents(value) };
    case "priceDiscountExpiresAt":
      return { priceDiscountExpiresAt: localInputToIso(value) };
    default:
      return { [name]: value.trim() };
  }
}

/**
 * Formulaire d'édition d'un produit (même principe que cbdsiv) : chaque champ
 * s'enregistre seul quand on le quitte, s'il est valide et a changé.
 * Pas de bouton « Enregistrer ».
 */
export function ProductForm({ product }: { product: AdminProduct }) {
  const updateProduct = useUpdateProduct();

  const { control, trigger, setError } = useForm<ProductFormValues>({
    resolver: zodResolver(productSchema),
    // `values` : le formulaire suit le produit en cache (mis à jour après chaque enregistrement)
    values: toFormValues(product),
    // keepDirtyValues : un enregistrement qui se termine n'écrase pas un champ en cours de saisie
    resetOptions: { keepDirtyValues: true, keepErrors: true },
  });

  const commit = (name: FieldName) => async (value: string) => {
    const isValid = await trigger(name);
    if (!isValid || value.trim() === toFormValues(product)[name]) {
      return;
    }
    try {
      await updateProduct.mutateAsync({ id: product.id, patch: toPatch(name, value) });
    } catch (error) {
      setApiErrors(error, setError, name);
    }
  };

  const field = (name: FieldName) => ({ control, name, onCommit: commit(name) });

  return (
    <div className="flex max-w-xl flex-col gap-8 xl:max-w-[1400px]">
      <section className="flex flex-col gap-4">
        <ProductPicturesField product={product} />
      </section>

      <div className="flex flex-col gap-8 xl:flex-row xl:gap-12">
        <section className="flex flex-col gap-4 xl:w-1/2">
          <h2 className="font-semibold">Informations</h2>
          <FormFieldWithValidation {...field("designation")} label="Désignation" />
          <FormFieldWithValidation
            {...field("slug")}
            label="Slug"
            description="Partie de l'adresse de la page produit. La modifier change l'adresse."
          />
          <FormFieldWithValidation {...field("shortDescription")} label="Description courte" type="textarea" rows={3} />
          <FormFieldWithValidation {...field("longDescription")} label="Description longue" type="textarea" rows={8} />
        </section>

        <section className="flex flex-col gap-4 xl:w-1/2">
          <h2 className="font-semibold">Prix</h2>
          <FormFieldWithValidation {...field("priceStandard")} label="Prix standard (€)" inputMode="decimal" />
          <FormFieldWithValidation
            {...field("priceDiscount")}
            label="Prix remisé (€)"
            inputMode="decimal"
            description="Vide : pas de remise."
          />
          <FormFieldWithValidation
            {...field("priceDiscountExpiresAt")}
            label="Fin de la remise"
            type="datetime"
            description="Vide : remise sans date de fin."
          />

          <div className="mt-4">
            <ProductCategoriesField product={product} />
          </div>
        </section>
      </div>

      <section className="flex flex-col gap-4 xl:w-1/2">
        <h2 className="font-semibold">Référencement (SEO)</h2>
        <FormFieldWithValidation {...field("metaTitle")} label="Meta title" />
        <FormFieldWithValidation {...field("metaDescription")} label="Meta description" type="textarea" rows={3} />
      </section>
    </div>
  );
}
