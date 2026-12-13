import { Input } from "@/components/admin/ui/input";
import { Label } from "@/components/admin/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/admin/ui/select";
import { Textarea } from "@/components/admin/ui/textarea";
import { cn } from "@/lib/admin/utils";

// Repris de notaire-martin (components/common/form-field.tsx), réduit aux
// types dont kdo-shop a besoin pour l'instant.

export type FormFieldType = "text" | "textarea" | "select" | "datetime";

export type FormFieldOption = {
  value: string;
  label: string;
};

export type FormFieldProps = {
  type?: FormFieldType;
  name: string;
  label?: string;
  value: string;
  onChange: (value: string) => void;
  onBlur?: () => void;
  error?: string;
  placeholder?: string;
  disabled?: boolean;
  /** Texte d'aide sous le champ */
  description?: React.ReactNode;
  /** Clavier mobile adapté (ex. "decimal" pour un prix) */
  inputMode?: React.HTMLAttributes<HTMLInputElement>["inputMode"];
  /** Options pour type="select" */
  options?: FormFieldOption[];
  /** Lignes pour type="textarea" */
  rows?: number;
  wrapperClassName?: string;
};

export function FormField({
  type = "text",
  name,
  label,
  value,
  onChange,
  onBlur,
  error,
  placeholder,
  disabled,
  description,
  inputMode,
  options,
  rows,
  wrapperClassName,
}: FormFieldProps) {
  return (
    <div className={cn("flex flex-col gap-2", wrapperClassName)}>
      {label && <Label htmlFor={name}>{label}</Label>}

      {type === "textarea" ? (
        <Textarea
          id={name}
          name={name}
          value={value}
          onChange={(event) => onChange(event.target.value)}
          onBlur={onBlur}
          placeholder={placeholder}
          disabled={disabled}
          rows={rows}
          aria-invalid={!!error}
        />
      ) : type === "select" ? (
        // `value` ne doit jamais être `undefined` (null = rien de sélectionné) : Base UI
        // choisit contrôlé / non contrôlé au premier rendu selon que `value` est undefined.
        <Select
          items={options}
          value={value || null}
          onValueChange={(newValue) => onChange((newValue as string | null) ?? "")}
          disabled={disabled}
        >
          <SelectTrigger id={name} className="w-full" aria-invalid={!!error} onBlur={onBlur}>
            <SelectValue placeholder={placeholder} />
          </SelectTrigger>
          <SelectContent>
            {options?.map((option) => (
              <SelectItem key={option.value} value={option.value}>
                {option.label}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      ) : (
        <Input
          id={name}
          name={name}
          type={type === "datetime" ? "datetime-local" : "text"}
          value={value}
          onChange={(event) => onChange(event.target.value)}
          onBlur={onBlur}
          placeholder={placeholder}
          disabled={disabled}
          inputMode={inputMode}
          aria-invalid={!!error}
        />
      )}

      {description && !error && <p className="text-xs text-muted-foreground">{description}</p>}
      {error && <p className="text-sm text-destructive">{error}</p>}
    </div>
  );
}
