/** What can have the focus. */
const FIELDS = "input, select, textarea, button";

/**
 * Moves the focus on when the element that has it goes away, for example a button that removed its own row.
 * Otherwise someone who uses the keyboard would have to start at the top of the window again.
 *
 * It goes to the last field or button of the closest part that is still there. If only the area itself is left, the
 * whole page has changed, and nothing happens.
 *
 * @param area - Everything inside of it is looked after.
 * @returns Ends it.
 */
export function keepFocus(area: HTMLElement): () => void {
  let parts: HTMLElement[] = [];

  /**
   * Remembers what is around the element that gets the focus. Later it can't be found out any more.
   *
   * @param event - Says which element it is.
   */
  function remember({ target }: FocusEvent): void {
    parts = [];
    for (let part = target as HTMLElement | null; part && part !== area; part = part.parentElement) parts.push(part);
  }

  /** Moves the focus if its element is gone and nothing else has taken it. */
  function look(): void {
    const isLost = parts[0]?.isConnected === false && !document.activeElement?.closest(FIELDS);
    if (!isLost) return;
    const next = parts
      .filter((part) => part.isConnected)
      .map((part) => [...part.querySelectorAll<HTMLElement>(FIELDS)].at(-1))
      .find((field) => field !== undefined);
    next?.focus();
  }

  const observer = new MutationObserver(look);
  observer.observe(area, { childList: true, subtree: true });
  area.addEventListener("focusin", remember);
  return () => {
    observer.disconnect();
    area.removeEventListener("focusin", remember);
  };
}
