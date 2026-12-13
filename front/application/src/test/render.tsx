import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { type RenderOptions, render, renderHook } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactElement, ReactNode } from "react";

/** QueryClient neuf pour chaque test : aucun cache partagé, pas de nouvel essai */
export function testQueryClient() {
  return new QueryClient({ defaultOptions: { queries: { retry: false }, mutations: { retry: false } } });
}

function wrapperFor(queryClient: QueryClient) {
  return function Wrapper({ children }: { children: ReactNode }) {
    return <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>;
  };
}

/** Rendu d'un composant qui utilise TanStack Query, avec `user` (userEvent) */
export function renderWithQuery(ui: ReactElement, options?: Omit<RenderOptions, "wrapper">) {
  const queryClient = testQueryClient();
  return {
    user: userEvent.setup(),
    queryClient,
    ...render(ui, { wrapper: wrapperFor(queryClient), ...options }),
  };
}

/** Rendu d'un hook qui utilise TanStack Query */
export function renderHookWithQuery<T>(hook: () => T, queryClient = testQueryClient()) {
  return { queryClient, ...renderHook(hook, { wrapper: wrapperFor(queryClient) }) };
}
