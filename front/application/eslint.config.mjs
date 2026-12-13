import { defineConfig, globalIgnores } from "eslint/config";
import nextVitals from "eslint-config-next/core-web-vitals";
import nextTs from "eslint-config-next/typescript";

const eslintConfig = defineConfig([
  ...nextVitals,
  ...nextTs,
  // Le site public ne doit JAMAIS importer le code de l'admin ni ses librairies
  // (shadcn, Base UI, lucide…) : elles finiraient dans le JS du site public.
  {
    files: ["src/**/*.{ts,tsx}"],
    // src/test : outils des tests, jamais envoyés au navigateur
    ignores: [
      "src/components/admin/**",
      "src/lib/admin/**",
      "src/app/kfp-admin/**",
      "src/app/login/**",
      "src/proxy.ts",
      "src/test/**",
    ],
    rules: {
      "no-restricted-imports": [
        "error",
        {
          patterns: [
            {
              group: [
                "@/components/admin/*",
                "@/lib/admin/*",
                "@base-ui/*",
                "lucide-react",
                "shadcn",
                "shadcn/*",
                "class-variance-authority",
                "clsx",
                "tailwind-merge",
              ],
              message: "Réservé à l'admin : le site public utilise ses composants faits main (src/ui).",
            },
          ],
        },
      ],
    },
  },
  // Override default ignores of eslint-config-next.
  globalIgnores([
    // Default ignores of eslint-config-next:
    ".next/**",
    "out/**",
    "build/**",
    "next-env.d.ts",
    // Rapports de couverture générés (make coverage-front)
    "coverage/**",
  ]),
]);

export default eslintConfig;
