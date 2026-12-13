"use client";

import { type Control, type FieldValues, type Path, useController } from "react-hook-form";

import { FormField, type FormFieldProps } from "./form-field";

type FormFieldWithValidationProps<TFieldValues extends FieldValues> = Omit<
  FormFieldProps,
  "name" | "value" | "onChange" | "onBlur" | "error"
> & {
  control: Control<TFieldValues>;
  name: Path<TFieldValues>;
  onValueChange?: (value: string) => void;
  /** Fired on blur with the current value — for fields that save themselves (no form submit). */
  onCommit?: (value: string) => void;
  className?: string;
  wrapperClassName?: string;
};

export const FormFieldWithValidation = <TFieldValues extends FieldValues>({
  control,
  name,
  onValueChange,
  onCommit,
  type,
  ...props
}: FormFieldWithValidationProps<TFieldValues>) => {
  const {
    field: { value, onChange, onBlur },
    fieldState: { error },
  } = useController({ control, name });

  const handleChange = (newValue: string) => {
    onChange(newValue);
    onValueChange?.(newValue);

    // Un select est un choix ponctuel, pas une saisie au clavier : on enregistre
    // tout de suite, sans attendre une sortie du champ qui peut ne jamais venir
    // (la fermeture de la liste ne fait pas toujours perdre le focus).
    if (type === "select") {
      onCommit?.(newValue);
    }
  };

  const stringValue = value ?? "";

  const handleBlur = () => {
    onBlur();
    onCommit?.(stringValue);
  };

  return (
    <FormField
      {...props}
      type={type}
      name={name}
      value={stringValue}
      onChange={handleChange}
      onBlur={handleBlur}
      error={error?.message}
    />
  );
};
