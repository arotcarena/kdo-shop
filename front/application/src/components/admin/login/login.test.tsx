import { screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { clearAuthToken, getAuthToken } from "@/lib/admin/auth";
import { mockApi } from "@/test/api";
import { renderWithQuery } from "@/test/render";
import { signToken } from "@/test/tokens";

import { Login } from ".";

const push = vi.fn();
let searchParams = new URLSearchParams();

vi.mock("next/navigation", () => ({
  useRouter: () => ({ push }),
  useSearchParams: () => searchParams,
}));

beforeEach(() => {
  push.mockReset();
  searchParams = new URLSearchParams();
});

afterEach(() => {
  vi.unstubAllGlobals();
  clearAuthToken();
});

/** Fausse route de connexion : répond avec ce statut et ce token */
function loginRespondsWith(status: number, token?: string) {
  return mockApi(({ path }) =>
    path === "/auth/login" ? Response.json(token ? { token } : { error: "Authentification requise" }, { status }) : undefined,
  );
}

async function submit(email: string, password: string) {
  const view = renderWithQuery(<Login />);
  if (email) await view.user.type(screen.getByLabelText("Email"), email);
  if (password) await view.user.type(screen.getByLabelText("Mot de passe"), password);
  await view.user.click(screen.getByRole("button", { name: "Se connecter" }));
  return view;
}

describe("connexion à l'admin", () => {
  it("connecte un admin et l'emmène dans l'admin", async () => {
    const token = signToken({ roles: ["ROLE_ADMIN"] }, "secret");
    const calls = loginRespondsWith(200, token);
    await submit("admin@kdo-shop.fr", "password");

    await vi.waitFor(() => expect(push).toHaveBeenCalledWith("/kfp-admin"));
    expect(calls).toEqual([
      { method: "POST", path: "/auth/login", body: { email: "admin@kdo-shop.fr", password: "password" } },
    ]);
    expect(getAuthToken()).toBe(token);
  });

  it("ramène à la page de l'admin demandée avant la connexion", async () => {
    searchParams = new URLSearchParams({ redirect: "/kfp-admin/produits/42" });
    loginRespondsWith(200, signToken({}, "secret"));
    await submit("admin@kdo-shop.fr", "password");
    await vi.waitFor(() => expect(push).toHaveBeenCalledWith("/kfp-admin/produits/42"));
  });

  it("ne redirige jamais hors de l'admin après la connexion", async () => {
    for (const redirect of ["https://pirate.example", "//pirate.example", "/"]) {
      searchParams = new URLSearchParams({ redirect });
      push.mockReset();
      loginRespondsWith(200, signToken({}, "secret"));
      const { unmount } = await submit("admin@kdo-shop.fr", "password");
      await vi.waitFor(() => expect(push).toHaveBeenCalledExactlyOnceWith("/kfp-admin"));
      unmount();
    }
  });

  it("refuse des identifiants incorrects", async () => {
    loginRespondsWith(401);
    await submit("admin@kdo-shop.fr", "mauvais");
    expect(await screen.findByText("Email ou mot de passe incorrect.")).toBeInTheDocument();
    expect(push).not.toHaveBeenCalled();
    expect(getAuthToken()).toBeUndefined();
  });

  it("refuse un compte qui n'est pas administrateur, sans garder son token", async () => {
    loginRespondsWith(200, signToken({ roles: ["ROLE_USER"] }, "secret"));
    await submit("client@kdo-shop.fr", "password");
    expect(await screen.findByText("Ce compte n'a pas accès à l'administration.")).toBeInTheDocument();
    expect(push).not.toHaveBeenCalled();
    expect(getAuthToken()).toBeUndefined();
  });

  it("signale une panne de l'API", async () => {
    loginRespondsWith(500);
    await submit("admin@kdo-shop.fr", "password");
    expect(await screen.findByText("La connexion a échoué, veuillez réessayer.")).toBeInTheDocument();
    expect(push).not.toHaveBeenCalled();
  });

  it("vérifie le formulaire avant d'appeler l'API", async () => {
    const calls = loginRespondsWith(200, signToken({}, "secret"));
    await submit("pas-un-email", "");
    expect(await screen.findByText("Adresse email invalide.")).toBeInTheDocument();
    expect(screen.getByText("Le mot de passe est requis.")).toBeInTheDocument();
    expect(calls).toEqual([]);
  });
});
