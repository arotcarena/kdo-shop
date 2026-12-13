"use client";

import { zodResolver } from "@hookform/resolvers/zod";
import { PlusIcon } from "lucide-react";
import { useRouter } from "next/navigation";
import { useState } from "react";
import { useForm } from "react-hook-form";

import { FormFieldWithValidation } from "@/components/admin/common/form-field-with-validation";
import { AdminButton } from "@/components/admin/ui/admin-button";
import { Dialog, DialogContent, DialogFooter, DialogHeader, DialogTitle } from "@/components/admin/ui/dialog";
import { useCreateProduct } from "@/lib/admin/requests/mutations/products";

import { type ProductCreateFormValues, productCreateSchema } from "./product-schema";

/** Bouton « Ajouter » collé en bas de page + fenêtre de création (comme cbdsiv) */
export function ProductAddControl() {
  const router = useRouter();
  const [open, setOpen] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const createProduct = useCreateProduct();

  const { control, handleSubmit, reset } = useForm<ProductCreateFormValues>({
    resolver: zodResolver(productCreateSchema),
    defaultValues: { designation: "" },
  });

  const handleOpenChange = (nextOpen: boolean) => {
    setOpen(nextOpen);
    if (!nextOpen) {
      setError(null);
      reset();
    }
  };

  const onSubmit = async ({ designation }: ProductCreateFormValues) => {
    setError(null);
    try {
      const { id } = await createProduct.mutateAsync({ designation });
      handleOpenChange(false);
      router.push(`/kfp-admin/produits/${id}`);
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
              <DialogTitle>Nouveau produit</DialogTitle>
            </DialogHeader>

            <div className="flex flex-col gap-4 py-4">
              <FormFieldWithValidation control={control} name="designation" label="Désignation" />
              {error && <p className="text-sm text-destructive">{error}</p>}
            </div>

            <DialogFooter>
              <AdminButton type="button" variant="outline" onClick={() => handleOpenChange(false)}>
                Annuler
              </AdminButton>
              <AdminButton type="submit" disabled={createProduct.isPending}>
                {createProduct.isPending ? "Création..." : "Valider"}
              </AdminButton>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
    </>
  );
}
