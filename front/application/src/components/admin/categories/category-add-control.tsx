"use client";

import { zodResolver } from "@hookform/resolvers/zod";
import { PlusIcon } from "lucide-react";
import { useRouter } from "next/navigation";
import { useState } from "react";
import { useForm } from "react-hook-form";

import { FormFieldWithValidation } from "@/components/admin/common/form-field-with-validation";
import { AdminButton } from "@/components/admin/ui/admin-button";
import { Dialog, DialogContent, DialogFooter, DialogHeader, DialogTitle } from "@/components/admin/ui/dialog";
import { useCreateCategory } from "@/lib/admin/requests/mutations/categories";
import { useGetCategoryOptions } from "@/lib/admin/requests/queries/categories";

import { parentOptions } from "./category-parent-options";
import { type CategoryCreateFormValues, ROOT_VALUE, categoryCreateSchema } from "./category-schema";

/** Bouton « Ajouter » + fenêtre de création : désignation et catégorie parente */
export function CategoryAddControl() {
  const router = useRouter();
  const [open, setOpen] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const createCategory = useCreateCategory();
  const { data: options = [] } = useGetCategoryOptions();

  const { control, handleSubmit, reset } = useForm<CategoryCreateFormValues>({
    resolver: zodResolver(categoryCreateSchema),
    defaultValues: { designation: "", parentId: ROOT_VALUE },
  });

  const handleOpenChange = (nextOpen: boolean) => {
    setOpen(nextOpen);
    if (!nextOpen) {
      setError(null);
      reset();
    }
  };

  const onSubmit = async ({ designation, parentId }: CategoryCreateFormValues) => {
    setError(null);
    try {
      const { id } = await createCategory.mutateAsync({
        designation,
        parentId: parentId === ROOT_VALUE ? null : parentId,
      });
      handleOpenChange(false);
      router.push(`/kfp-admin/categories/${id}`);
    } catch {
      setError("La création a échoué. Veuillez réessayer.");
    }
  };

  return (
    <>
      <div className="sticky inset-x-0 bottom-0 px-2 py-2 lg:py-4">
        <AdminButton className="w-full lg:w-96" onClick={() => setOpen(true)}>
          <PlusIcon className="size-4" />
          Ajouter
        </AdminButton>
      </div>

      <Dialog open={open} onOpenChange={handleOpenChange}>
        <DialogContent className="lg:!max-w-lg">
          <form onSubmit={handleSubmit(onSubmit)}>
            <DialogHeader>
              <DialogTitle>Nouvelle catégorie</DialogTitle>
            </DialogHeader>

            <div className="flex flex-col gap-4 py-4">
              <FormFieldWithValidation control={control} name="designation" label="Désignation" />
              <FormFieldWithValidation
                control={control}
                name="parentId"
                label="Catégorie parente"
                type="select"
                options={parentOptions(options)}
              />
              {error && <p className="text-sm text-destructive">{error}</p>}
            </div>

            <DialogFooter>
              <AdminButton type="button" variant="outline" onClick={() => handleOpenChange(false)}>
                Annuler
              </AdminButton>
              <AdminButton type="submit" disabled={createCategory.isPending}>
                {createCategory.isPending ? "Création..." : "Valider"}
              </AdminButton>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
    </>
  );
}
