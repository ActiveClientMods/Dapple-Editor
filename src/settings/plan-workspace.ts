/**
 * Works out where komorebi puts the windows of a workspace. `docs/layouts.md` says how this was measured.
 *
 * @packageDocumentation
 */
import type { JsonValue } from "../backend/generated/serde_json/JsonValue";
import type { Setting } from "../backend/generated/Setting";
import { arrange, isKnownLayout } from "../layouts/arrange";
import type { Flip } from "../layouts/flip";
import { type LayoutOptions, PLAIN_OPTIONS } from "../layouts/layout";
import { inset, type Rectangle } from "../layouts/rectangle";
import { isObject, type JsonObject, valueAt } from "./values";
import { toText } from "./words";

/** What the drawing of a workspace depends on. */
export interface Scene {
  /** The whole settings file. */
  readonly whole: JsonValue;
  /** All settings that komorebi knows, for their defaults. */
  readonly known: readonly Setting[];
  /** The position of the monitor in the file. */
  readonly monitor: number;
  /** The position of the workspace on this monitor. */
  readonly workspace: number;
  /** The monitor without the taskbar. */
  readonly workArea: Rectangle;
  /** How many windows are open. The last one has the focus. */
  readonly count: number;
}

/** A workspace whose windows have known places. */
interface DrawnWorkspace {
  /** Tells it from the others. */
  readonly kind: "drawn";
  /** The layout that counts for this number of windows. */
  readonly layout: string;
  /** The places of the windows, in the order in which komorebi counts them. */
  readonly windows: readonly Rectangle[];
}

/** A workspace with a layout that Dapple can't draw. */
interface UnknownWorkspace {
  /** Tells it from the others. */
  readonly kind: "unknown";
  /** The layout. */
  readonly layout: string;
}

/** A workspace where komorebi doesn't arrange windows. */
interface LooseWorkspace {
  /** Tells it from the others. */
  readonly kind: "loose";
}

/** What is known about the windows of a workspace. */
export type WorkspacePlan = DrawnWorkspace | UnknownWorkspace | LooseWorkspace;

/** What komorebi 0.1.41 uses if neither the file nor the schema says anything. */
const DEFAULTS: Readonly<Record<string, JsonValue>> = {
  default_workspace_padding: 10,
  default_container_padding: 10,
  border: true,
  border_width: 8,
  border_offset: -1,
};

/** The layout of a workspace that names none. */
const FIRST_LAYOUT = "BSP";

/** Up to how many windows the work area offset by number of windows is used if the file doesn't say it. */
const FIRST_LIMIT = 1;

/** The ways to mirror a layout. */
const FLIPS: readonly unknown[] = ["Horizontal", "Vertical", "HorizontalAndVertical"] satisfies Flip[];

/**
 * Reads a number.
 *
 * @param value - Any value.
 * @returns The number, or nothing if it is something else.
 */
function toNumber(value: JsonValue | undefined): number | undefined {
  return typeof value === "number" ? value : undefined;
}

/**
 * Finds the rule for a number of windows.
 *
 * @param rules - Values under the number of windows from which on they count.
 * @param count - The number of windows.
 * @returns The value under the highest number that fits, or nothing.
 */
function ruleFor(rules: JsonValue | undefined, count: number): JsonValue | undefined {
  if (!isObject(rules)) return undefined;
  const fitting = Object.keys(rules).filter((from) => Number(from) <= count);
  const highest = fitting.toSorted((one, other) => Number(one) - Number(other)).at(-1);
  return highest === undefined ? undefined : (rules[highest] ?? undefined);
}

/**
 * Takes an offset off an area.
 *
 * @param area - The area.
 * @param offset - The offset from the file. `right` and `bottom` are taken from the size and are no edges.
 * @returns What is left.
 */
function shrink(area: Rectangle, offset: JsonValue | undefined): Rectangle {
  const edge = (name: string) => toNumber(valueAt(offset, [name])) ?? 0;
  return {
    left: area.left + edge("left"),
    top: area.top + edge("top"),
    width: area.width - edge("right"),
    height: area.height - edge("bottom"),
  };
}

/**
 * Reads the shares of columns or rows.
 *
 * @param value - The list from the file.
 * @returns The shares up to the first gap.
 */
function toRatios(value: JsonValue | undefined): number[] {
  if (!Array.isArray(value)) return [];
  const end = value.findIndex((ratio) => typeof ratio !== "number");
  return (end < 0 ? value : value.slice(0, end)).map(Number);
}

/**
 * Reads the options of a layout.
 *
 * @param value - The options from the file.
 * @returns The same with everything that is needed to draw.
 */
function toOptions(value: JsonValue | undefined): LayoutOptions {
  const atLeastOne = (number: number | undefined) => (number === undefined ? undefined : Math.max(1, number));
  return {
    columnRatios: toRatios(valueAt(value, ["column_ratios"])),
    rowRatios: toRatios(valueAt(value, ["row_ratios"])),
    gridRows: atLeastOne(toNumber(valueAt(value, ["grid", "rows"]))),
    scrollingColumns: atLeastOne(toNumber(valueAt(value, ["scrolling", "columns"]))) ?? PLAIN_OPTIONS.scrollingColumns,
    isFocusCentred: valueAt(value, ["scrolling", "center_focused_column"]) === true,
  };
}

/**
 * Finds the options that count for a layout. The defaults for all workspaces only count for a workspace
 * that has no options at all.
 *
 * @param workspace - The workspace.
 * @param defaults - The defaults for this layout, if there are any.
 * @param count - The number of windows.
 * @returns The options from the file.
 */
function optionsFor(workspace: JsonObject, defaults: JsonValue | undefined, count: number): JsonValue | undefined {
  const has = (name: string) => valueAt(workspace, [name]) !== undefined;
  const source = has("layout_options") || has("layout_options_rules") ? workspace : defaults;
  return ruleFor(valueAt(source, ["layout_options_rules"]), count) ?? valueAt(source, ["layout_options"]);
}

/**
 * Works out where the windows of a workspace go.
 *
 * @param scene - What it depends on.
 * @returns The places, or why there are none.
 */
export function planWorkspace({ whole, known, monitor, workspace, workArea, count }: Scene): WorkspacePlan {
  const monitorSettings = valueAt(whole, ["monitors", monitor]);
  const found = valueAt(monitorSettings, ["workspaces", workspace]);
  const settings = isObject(found) ? found : {};
  if (settings["tile"] === false) return { kind: "loose" };

  const everywhere = (name: string) =>
    valueAt(whole, [name]) ?? known.find((setting) => setting.name === name)?.default ?? DEFAULTS[name];
  const layout = toText(ruleFor(settings["layout_rules"], count) ?? valueAt(settings, ["layout"]) ?? FIRST_LAYOUT);
  if (!isKnownLayout(layout)) return { kind: "unknown", layout };

  // The closest value of a padding
  const padding = (name: string) =>
    toNumber(valueAt(settings, [name]) ?? valueAt(monitorSettings, [name]) ?? everywhere(`default_${name}`)) ?? 0;
  const border =
    everywhere("border") === false
      ? 0
      : (toNumber(everywhere("border_width")) ?? 0) + (toNumber(everywhere("border_offset")) ?? 0);

  const flip = valueAt(settings, ["layout_flip"]);
  const windows = arrange(
    layout,
    {
      area: inset(freeArea(), padding("workspace_padding")),
      count,
      focused: count - 1,
      options: toOptions(optionsFor(settings, valueAt(whole, ["layout_defaults", layout]), count)),
    },
    FLIPS.includes(flip) ? (flip as Flip) : undefined,
  );
  return {
    kind: "drawn",
    layout,
    windows: windows.map((window) => inset(window, padding("container_padding") + border)),
  };

  /**
   * Takes both offsets off the work area.
   *
   * @returns The part of the monitor for this workspace.
   */
  function freeArea(): Rectangle {
    const offset =
      ruleFor(settings["work_area_offset_rules"], count) ??
      valueAt(settings, ["work_area_offset"]) ??
      valueAt(monitorSettings, ["work_area_offset"]) ??
      everywhere("global_work_area_offset");
    const area = shrink(workArea, offset);
    const limit = toNumber(valueAt(monitorSettings, ["window_based_work_area_offset_limit"])) ?? FIRST_LIMIT;
    const isOffsetByCount = settings["apply_window_based_work_area_offset"] !== false && count <= limit;
    return isOffsetByCount ? shrink(area, valueAt(monitorSettings, ["window_based_work_area_offset"])) : area;
  }
}
