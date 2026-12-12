"use client";

import { useEffect, useState } from "react";

/**
 * True on touch devices (mobile/tablet), false on devices with a precise
 * pointer (desktop) — used to switch between tap-to-reveal and hover-to-reveal
 * interactions.
 */
export function useIsTouching() {
  const [isTouching, setIsTouching] = useState(false);

  useEffect(() => {
    const mediaQuery = window.matchMedia("(pointer: coarse)");

    const update = () => {
      setIsTouching(mediaQuery.matches);
    };

    update();
    mediaQuery.addEventListener("change", update);

    return () => mediaQuery.removeEventListener("change", update);
  }, []);

  return isTouching;
}
