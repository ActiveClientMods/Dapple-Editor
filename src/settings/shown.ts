import type { Setting } from "../backend/generated/Setting";
import type { JsonValue } from "../backend/generated/serde_json/JsonValue";

/**
 * Tells whether a setting is worth a line on a page.
 *
 * @param setting - The setting.
 * @param value - Its value in the file.
 * @returns False for a fixed value, and for something outdated that nobody uses.
 */
export function isWorthShowing(setting: Setting, value: JsonValue | undefined): boolean {
  const isFixed = setting.isRequired && setting.kind.kind === "choice" && setting.kind.choices.length === 1;
  return !isFixed && (!setting.isOutdated || value !== undefined);
}
