/**
 * Conversions entre les valeurs de l'API et celles des champs de formulaire
 * (toujours des chaînes, pour react-hook-form).
 */

/** "12,90", "12.9" ou "12" */
export const PRICE_PATTERN = /^\d+([.,]\d{1,2})?$/;

/** 1290 → "12,90" */
export function centsToInput(cents: number | null): string {
  return cents === null ? "" : (cents / 100).toFixed(2).replace(".", ",");
}

/** "12,90" → 1290 (à n'appeler que sur une valeur validée par PRICE_PATTERN) */
export function inputToCents(value: string): number {
  const [euros, decimals = ""] = value.trim().replace(",", ".").split(".");
  return Number(euros) * 100 + Number(decimals.padEnd(2, "0"));
}

/** ISO (UTC) → "2026-12-31T23:59" dans le fuseau du navigateur (input datetime-local) */
export function isoToLocalInput(iso: string | null): string {
  if (!iso) return "";
  const date = new Date(iso);
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

/** "2026-12-31T23:59" (heure locale) → ISO UTC, ou null si vide */
export function localInputToIso(value: string): string | null {
  return value ? new Date(value).toISOString() : null;
}

/** Même règle que l'API : minuscules, chiffres et tirets simples */
export const SLUG_PATTERN = /^[a-z0-9]+(-[a-z0-9]+)*$/;
export const SLUG_MESSAGE = "Uniquement des minuscules sans accent, des chiffres et des tirets.";
