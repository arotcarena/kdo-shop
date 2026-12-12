import type { HTMLAttributes } from "react";

/** Simple cadre bordé, pour les listings */
export function Card({ className, ...props }: HTMLAttributes<HTMLDivElement>) {
  return <div className={`rounded-lg border border-neutral-200 bg-white p-4 ${className ?? ""}`} {...props} />;
}
