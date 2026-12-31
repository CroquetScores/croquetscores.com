import { useLayoutEffect, useRef } from "react";

/**
 * Passes over a press while the one before it is still being done, so that a
 * button pressed twice by mistake asks the site once.
 *
 * `settled` is whether the page has nothing of its own being done, and says
 * what came of the last: a list is not settled until it has been asked for
 * again, since until then it offers what could be done before.
 *
 * `begin` is called as something is about to be asked for, and answers whether
 * it may be; where it may, the caller must stop being settled until it is
 * done, which is what lets the next press through. `free` answers the same and
 * begins nothing, for what is drawn or closed before anything is asked for.
 */
export const useOneAtATime = (
  settled: boolean,
): { readonly free: () => boolean; readonly begin: () => boolean } => {
  // A ref beside what the page is drawn from, since a second press can come
  // before the first has been drawn, and would find the page as it was.
  const underway = useRef(false);
  // As the page is drawn settled and not after, so that it never looks ready
  // for a press it would pass over.
  useLayoutEffect(() => {
    if (settled) underway.current = false;
  }, [settled]);

  const free = (): boolean => settled && !underway.current;
  const begin = (): boolean => {
    if (!free()) return false;
    underway.current = true;
    return true;
  };
  return { free, begin };
};
