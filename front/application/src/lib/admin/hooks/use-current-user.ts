"use client";

import { useSyncExternalStore } from "react";

import { getAuthToken } from "../auth";
import { decodeTokenPayload } from "../token";

const noop = () => () => {};

/** Email de l'admin connecté, lu dans le token (null côté serveur) */
export function useCurrentUserEmail(): string | null {
  return useSyncExternalStore(
    noop,
    () => {
      const token = getAuthToken();
      return token ? (decodeTokenPayload(token)?.email ?? null) : null;
    },
    () => null,
  );
}
