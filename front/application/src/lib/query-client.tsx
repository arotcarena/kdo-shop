"use client";

import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import type { ReactNode } from "react";

/**
 * Un seul QueryClient pour tout le navigateur (singleton de module) : le cache
 * TanStack survit aux navigations, même si plusieurs <QueryProvider> sont
 * montés à différents endroits de l'arbre.
 *
 * Le provider n'est PAS dans le layout racine : on ne l'ajoute qu'autour des
 * composants qui appellent l'API depuis le client. Le code de TanStack n'est
 * ainsi chargé que sur les pages qui en ont besoin.
 */
let browserQueryClient: QueryClient | undefined;

function getQueryClient(): QueryClient {
  // Côté serveur (SSR) : un client par rendu, jamais partagé entre visiteurs
  if (typeof window === "undefined") {
    return makeQueryClient();
  }
  browserQueryClient ??= makeQueryClient();
  return browserQueryClient;
}

function makeQueryClient(): QueryClient {
  return new QueryClient({
    defaultOptions: {
      queries: {
        // Le catalogue bouge peu : pas de refetch au moindre focus de fenêtre
        staleTime: 60_000,
        refetchOnWindowFocus: false,
      },
    },
  });
}

export function QueryProvider({ children }: { children: ReactNode }) {
  return <QueryClientProvider client={getQueryClient()}>{children}</QueryClientProvider>;
}
