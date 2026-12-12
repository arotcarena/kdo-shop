import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

/** Fusion de classes Tailwind (composants shadcn de l'admin uniquement) */
export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}
