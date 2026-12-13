import { expect, test } from "@playwright/test";

/**
 * Parcours d'un visiteur : page catégorie (rendue par le serveur Next à
 * partir de l'API), photos servies par l'API, puis page produit.
 * Traverse toute la chaîne : navigateur → Next (SSR) → API → PostgreSQL → fichiers.
 */
test("un visiteur parcourt une catégorie puis ouvre un produit", async ({ page }) => {
  await page.goto("/categorie/bougies");

  await expect(page.getByRole("heading", { level: 1, name: "Bougies" })).toBeVisible();

  // Sous-catégories en cards, avec leur petite photo
  const subcategories = page.getByRole("navigation", { name: "Sous-catégories" });
  await expect(subcategories.getByRole("link", { name: "Bougies parfumées" })).toBeVisible();

  // Card du premier produit : photo réellement chargée (vignette 250 × 250 de l'API)
  const firstCard = page.getByRole("region", { name: "Produits" }).getByRole("link").first();
  const picture = firstCard.getByRole("img");
  await picture.scrollIntoViewIfNeeded();
  await expect(picture).toHaveAttribute("src", /\/media\/cache\/product_card\//);
  await expect.poll(() => picture.evaluate((img: HTMLImageElement) => img.naturalWidth)).toBe(250);

  const productName = await firstCard.getByRole("heading").innerText();
  await firstCard.click();

  await expect(page).toHaveURL(/\/produit\//);
  await expect(page.getByRole("heading", { level: 1, name: productName })).toBeVisible();
  // Photo principale en 1200 px
  const mainPicture = page.getByRole("region", { name: "Photos" }).getByRole("img").first();
  await expect.poll(() => mainPicture.evaluate((img: HTMLImageElement) => img.naturalWidth)).toBe(1200);
});
