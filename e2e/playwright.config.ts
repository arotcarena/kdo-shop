import { defineConfig, devices } from "@playwright/test";

/**
 * Tests E2E, lancés dans le conteneur Playwright de compose.test.yaml
 * (`make test-e2e`), qui partage le réseau du front de test : le site est
 * sur http://localhost:3000, l'API de test sur http://api-test:8080.
 *
 * Les données sont celles des fixtures, régénérées avant chaque lancement
 * (catalogue déterministe : mêmes catégories, mêmes produits).
 */
const isCI = !!process.env.CI;

export default defineConfig({
  testDir: "./tests",
  outputDir: "./results",
  fullyParallel: true,
  // Un test.only oublié fait échouer la CI
  forbidOnly: isCI,
  // Pas de nouvelle tentative : un test instable doit être corrigé, pas masqué
  retries: 0,
  reporter: isCI
    ? [["list"], ["html", { outputFolder: "./report", open: "never" }], ["junit", { outputFile: "./results/junit.xml" }]]
    : [["list"]],
  use: {
    baseURL: process.env.E2E_BASE_URL ?? "http://localhost:3000",
    // Trace (DOM, réseau, captures) gardée uniquement en cas d'échec
    trace: "retain-on-failure",
  },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
});
