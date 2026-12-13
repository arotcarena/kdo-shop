"use client";

import { useEffect, useState } from "react";

const DEBOUNCE_DELAY_MS = 300;
const MIN_SEARCH_LENGTH = 3;

/**
 * Tracks the raw input value immediately, but only "commits" it (e.g. to
 * trigger a query) after DEBOUNCE_DELAY_MS of inactivity, and only once it's
 * empty (reset) or at least MIN_SEARCH_LENGTH characters long — 1-2 character
 * inputs are ignored rather than committed.
 */
export function useDebouncedSearch() {
  const [inputValue, setInputValue] = useState("");
  const [committedValue, setCommittedValue] = useState("");

  useEffect(() => {
    const timeout = setTimeout(() => {
      if (inputValue.length === 0 || inputValue.length >= MIN_SEARCH_LENGTH) {
        setCommittedValue(inputValue);
      }
    }, DEBOUNCE_DELAY_MS);

    return () => clearTimeout(timeout);
  }, [inputValue]);

  return { inputValue, setInputValue, committedValue };
}
