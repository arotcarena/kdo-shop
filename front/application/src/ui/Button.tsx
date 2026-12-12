import type { ButtonHTMLAttributes } from "react";

type Variant = "primary" | "ghost";

type ButtonProps = ButtonHTMLAttributes<HTMLButtonElement> & {
  /** primary : bouton plein ; ghost : bouton discret (menus, icônes). primary par défaut */
  variant?: Variant;
  /**
   * Bouton carré ne contenant qu'une icône.
   * Donner alors un `aria-label` : c'est le seul libellé lu par les lecteurs d'écran.
   */
  iconOnly?: boolean;
};

const base =
  "inline-flex items-center justify-center gap-2 rounded-md text-sm font-medium transition-colors " +
  "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-neutral-900 " +
  "disabled:pointer-events-none disabled:opacity-50 cursor-pointer";

const variants: Record<Variant, string> = {
  primary: "bg-neutral-900 text-white hover:bg-neutral-700",
  ghost: "text-neutral-900 hover:bg-neutral-100",
};

export function Button({ variant = "primary", iconOnly = false, className, type = "button", ...props }: ButtonProps) {
  const size = iconOnly ? "size-10" : "h-10 px-4";
  return <button type={type} className={`${base} ${variants[variant]} ${size} ${className ?? ""}`} {...props} />;
}
