import type { JsonValue } from "../backend/generated/serde_json/JsonValue";
import type { Setting } from "../backend/generated/Setting";
import { type SettingsPath, valueAt } from "./values";

/** What komorebi 0.1.41 uses if neither the file nor the schema says anything. `docs/look.md`, `docs/layouts.md` and `docs/animations.md` say how this was measured. */
const DEFAULTS: Readonly<Record<string, JsonValue>> = {
  default_workspace_padding: 10,
  default_container_padding: 10,
  border: true,
  border_width: 8,
  border_offset: -1,
  border_style: "System",
  border_implementation: "Komorebi",
  border_colours: {
    single: "#42a5f5",
    stack: "#00a542",
    monocle: "#ff3399",
    floating: "#f5f5a5",
    unfocused: "#808080",
  },
  transparency: false,
  transparency_alpha: 200,
  stackbar: {
    mode: "Never",
    height: 40,
    label: "Process",
    tabs: { width: 200, background: "#333333", focused_text: "#ffffff", unfocused_text: "#b3b3b3" },
  },
  animation: { enabled: false, duration: 250, fps: 60, style: "Linear" },
};

/** Finds the value that komorebi uses for a setting. */
export type Lookup = (...path: SettingsPath) => JsonValue | undefined;

/**
 * Prepares to look up what komorebi uses, also for settings that the file doesn't have.
 *
 * @param whole - The whole settings file.
 * @param known - All settings that komorebi knows. Those at the top can name their default.
 * @returns A function that takes the way to a setting.
 */
export function lookUp(whole: JsonValue, known: readonly Setting[]): Lookup {
  return (...path) =>
    valueAt(whole, path) ??
    (path.length === 1 ? known.find((setting) => setting.name === path[0])?.default : undefined) ??
    valueAt(DEFAULTS, path);
}

/**
 * Reads a number.
 *
 * @param value - Any value.
 * @returns The number, or nothing if it is something else.
 */
export function toNumber(value: JsonValue | undefined): number | undefined {
  return typeof value === "number" ? value : undefined;
}
