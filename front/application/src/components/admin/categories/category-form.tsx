"use client";

import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";

import { setApiErrors } from "@/components/admin/common/api-violations";
import { FormFieldWithValidation } from "@/components/admin/common/form-field-with-validation";
import { useUpdateCategory } from "@/lib/admin/requests/mutations/categories";
import { useGetCategoryOptions } from "@/lib/admin/requests/queries/categories";
import type { AdminCategory, CategoryPatch } from "@/lib/admin/types";

import { parentOptions } from "./category-parent-options";
import { CategoryPicturesFields } from "./category-pictures-fields";
import { type CategoryFormValues, ROOT_VALUE, categorySchema } from "./category-schema";

type FieldName = keyof CategoryFormValues;

function toFormValues(category: AdminCategory): CategoryFormValues {
  return {
    designation: category.designation,
    slug: category.slug,
    parentId: category.parentId ?? ROOT_VALUE,
    shortDescription: category.shortDescription,
    longDescription: category.longDescription,
    metaTitle: category.metaTitle,
    metaDescription: category.metaDescription,
  };
}

function toPatch(name: FieldName, value: string): CategoryPatch {
  if (name === "parentId") {
    return { parentId: value === ROOT_VALUE ? null : value };
  }
  return { [name]: value.trim() };
}

/** Édition d'une catégorie : chaque champ s'enregistre quand on le quitte (comme cbdsiv) */
export function CategoryForm({ category }: { category: AdminCategory }) {
  const updateCategory = useUpdateCategory();
  const { data: options = [] } = useGetCategoryOptions();

  const { control, trigger, setError } = useForm<CategoryFormValues>({
    resolver: zodResolver(categorySchema),
    values: toFormValues(category),
    // Un enregistrement qui se termine n'écrase pas un champ en cours de saisie
    resetOptions: { keepDirtyValues: true, keepErrors: true },
  });

  const commit = (name: FieldName) => async (value: string) => {
    const isValid = await trigger(name);
    if (!isValid || value.trim() === toFormValues(category)[name]) {
      return;
    }
    try {
      await updateCategory.mutateAsync({ id: category.id, patch: toPatch(name, value) });
    } catch (error) {
      setApiErrors(error, setError, name);
    }
  };

  const field = (name: FieldName) => ({ control, name, onCommit: commit(name) });

  return (
    <div className="flex max-w-xl flex-col gap-8 xl:max-w-[1400px]">
      <section className="flex flex-col gap-4">
        <h2 className="font-semibold">Photos</h2>
        <CategoryPicturesFields category={category} />
      </section>

      <div className="flex flex-col gap-8 xl:flex-row xl:gap-12">
        <section className="flex flex-col gap-4 xl:w-1/2">
          <h2 className="font-semibold">Informations</h2>
          <FormFieldWithValidation {...field("designation")} label="Désignation" />
          <FormFieldWithValidation
            {...field("slug")}
            label="Slug"
            description="Partie de l'adresse de la page catégorie. La modifier change l'adresse."
          />
          <FormFieldWithValidation
            {...field("parentId")}
            label="Catégorie parente"
            type="select"
            options={parentOptions(options, category.id)}
            description="Déplacer une catégorie déplace aussi ses sous-catégories et leurs produits."
          />
          <FormFieldWithValidation {...field("shortDescription")} label="Description courte" type="textarea" rows={3} />
          <FormFieldWithValidation {...field("longDescription")} label="Description longue" type="textarea" rows={8} />
        </section>

        <section className="flex flex-col gap-4 xl:w-1/2">
          <h2 className="font-semibold">Référencement (SEO)</h2>
          <FormFieldWithValidation {...field("metaTitle")} label="Meta title" />
          <FormFieldWithValidation {...field("metaDescription")} label="Meta description" type="textarea" rows={3} />
        </section>
      </div>
    </div>
  );
}
