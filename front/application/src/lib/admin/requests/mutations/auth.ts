import { useMutation } from "@tanstack/react-query";

import { API_URL } from "@/lib/api/client";

import { setAuthToken } from "../../auth";
import { ROLE_ADMIN, decodeTokenPayload } from "../../token";

type LoginPayload = { email: string; password: string };

export class LoginError extends Error {}

/**
 * Connexion : pas encore de token à ce moment-là, donc appel direct (pas
 * `adminRequest`, qui redirigerait vers /login sur une 401).
 * Seuls les admins peuvent entrer dans l'admin.
 */
export const useLogin = () =>
  useMutation({
    mutationFn: async (payload: LoginPayload) => {
      const response = await fetch(`${API_URL}/auth/login`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(payload),
      });
      if (response.status === 401) throw new LoginError("Email ou mot de passe incorrect.");
      if (!response.ok) throw new LoginError("La connexion a échoué, veuillez réessayer.");

      const { token } = (await response.json()) as { token: string };
      if (!decodeTokenPayload(token)?.roles.includes(ROLE_ADMIN)) {
        throw new LoginError("Ce compte n'a pas accès à l'administration.");
      }
      setAuthToken(token);
    },
  });
