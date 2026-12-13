// Créé une seule fois : instancier un Intl.NumberFormat est coûteux
const euro = new Intl.NumberFormat("fr-FR", { style: "currency", currency: "EUR" });

/** Centimes → "12,90 €" */
export function formatPrice(cents: number): string {
  return euro.format(cents / 100);
}
