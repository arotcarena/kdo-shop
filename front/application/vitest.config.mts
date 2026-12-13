import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

/**
 * Vitest, en deux projets lancés séparément ou ensemble :
 * - unit       : fonctions pures (*.test.ts), environnement Node, le plus rapide ;
 * - components : composants React (*.test.tsx) avec Testing Library, dans jsdom.
 *
 * Les Server Components async ne sont pas testables ici (limite de Vitest,
 * voir la doc de Next) : ils sont couverts par les tests E2E (e2e/).
 */
export default defineConfig({
  // Alias "@/…" du tsconfig, lus nativement par Vite
  resolve: { tsconfigPaths: true },
  test: {
    // Tests indépendants : fichiers en parallèle, aucune dépendance à l'ordre
    restoreMocks: true,
    projects: [
      {
        extends: true,
        test: {
          name: "unit",
          environment: "node",
          include: ["src/**/*.test.ts"],
        },
      },
      {
        extends: true,
        plugins: [react()],
        test: {
          name: "components",
          environment: "jsdom",
          include: ["src/**/*.test.tsx"],
          setupFiles: ["./vitest.setup.ts"],
        },
      },
    ],
    coverage: {
      provider: "v8",
      reportsDirectory: "coverage",
      include: ["src/**/*.{ts,tsx}"],
      // src/test : outils partagés des tests
      exclude: ["src/**/*.test.{ts,tsx}", "src/test/**", "src/components/admin/ui/**"],
      // text-summary : console ; html : rapport local ; lcov : CI (Codecov, SonarQube…)
      reporter: ["text-summary", "html", "lcov"],
    },
  },
});
