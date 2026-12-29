/**
 * Leads to one setting on a page: opens what is around it, scrolls to it and puts the focus there.
 *
 * @packageDocumentation
 */
import { getContext, setContext } from "svelte";
import { isSame, type SettingsPath } from "../../settings/values";

/** Under which key the components of a page find the target. */
const KEY = Symbol("target");

/** What can have the focus in a row. */
const FIELDS = "input, select, textarea, button";

/**
 * Tells all components below which setting the page leads to.
 *
 * @param target - The way to it.
 */
export function setTarget(target: SettingsPath): void {
  setContext(KEY, target);
}

/**
 * Finds out which setting the page leads to.
 *
 * @returns The way to it. It is empty if there is none.
 */
export function getTarget(): SettingsPath {
  return getContext<SettingsPath | undefined>(KEY) ?? [];
}

/**
 * Tells whether a setting is the target or holds it.
 *
 * @param path - The way to the setting.
 * @param target - The way to the target.
 * @returns Whether it has to be open to see the target.
 */
export function isAround(path: SettingsPath, target: SettingsPath): boolean {
  return target.length >= path.length && isSame([...path], target.slice(0, path.length));
}

/**
 * Names the row of a setting, so that it can be found.
 *
 * @param path - The way to the setting.
 * @returns The id for its element.
 */
export function rowId(path: SettingsPath): string {
  return `setting-${encodeURIComponent(JSON.stringify(path))}`;
}

/**
 * Scrolls to the target, or to the closest setting around it that has a row, and puts the focus there.
 *
 * @param page - The page with the rows.
 * @param target - The way to the target. Without one, nothing happens.
 */
export function reveal(page: HTMLElement, target: SettingsPath): void {
  if (target.length === 0) return;
  const ways = target.map((_, index) => target.slice(0, target.length - index));
  const row = ways.map((way) => document.getElementById(rowId(way))).find((element) => element !== null);
  row?.setAttribute("data-target", "");
  row?.scrollIntoView({ block: "center" });
  (row ?? page).querySelector<HTMLElement>(FIELDS)?.focus({ preventScroll: true });
}
