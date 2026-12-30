/**
 * Reads how komorebi draws borders, tabs and windows without the focus. `docs/look.md` says how this was measured.
 *
 * @packageDocumentation
 */
import type { JsonValue } from "../backend/generated/serde_json/JsonValue";
import type { Setting } from "../backend/generated/Setting";
import { isHex } from "../components/colour";
import { toHex } from "./colours";
import { lookUp, toNumber } from "./defaults";
import { themeColour } from "./theme-colours";
import { valueAt } from "./values";
import { toText } from "./words";

/** What can have the focus. Each has a border colour of its own. */
export const FOCUSES = ["single", "stack", "monocle", "floating"] as const;

/** One of the things that can have the focus. */
export type Focus = (typeof FOCUSES)[number];

/** How borders look. */
export interface BorderLook {
  /** The width in pixels. */
  readonly width: number;
  /** The distance to the window in pixels. */
  readonly offset: number;
  /** Whether Windows draws them, as a thin line without a width of its own. */
  readonly isThin: boolean;
  /** Whether their corners are round. */
  readonly isRound: boolean;
  /** Their colours. An unknown one is missing. */
  readonly colours: Readonly<Record<Focus | "unfocused", string | undefined>>;
}

/** How the tabs above windows look. */
export interface TabsLook {
  /** Whether they are above all windows, only above a stack, or nowhere. */
  readonly mode: "always" | "onStack" | "never";
  /** Whether they show the title of a window instead of its program. */
  readonly hasTitles: boolean;
  /** The width in pixels. */
  readonly width: number;
  /** The height in pixels. */
  readonly height: number;
  /** The font, if the file names one. */
  readonly family: string | undefined;
  /** The size of the font in pixels, if the file names one. */
  readonly size: number | undefined;
  /** The colour behind the text. */
  readonly background: string | undefined;
  /** The colour of the text of the window that is on top. */
  readonly focused: string | undefined;
  /** The colour of the text of the others. */
  readonly unfocused: string | undefined;
}

/** How komorebi draws everything around windows. */
export interface Look {
  /** Whether the settings turn borders off. */
  readonly areBordersOff: boolean;
  /** The borders, or nothing if none can be seen. */
  readonly border: BorderLook | undefined;
  /** The tabs. */
  readonly tabs: TabsLook;
  /** Whether windows without the focus are transparent. */
  readonly isTransparent: boolean;
  /** How opaque a window without the focus is when transparency is on, from 0 to 1. */
  readonly fadedOpacity: number;
  /** Whether nobody knows the colours, as the theme has only a name. */
  readonly hasUnknownColours: boolean;
}

/** The largest value of a transparency. */
const OPAQUE = 255;

/**
 * Reads how komorebi draws everything around windows.
 *
 * @param whole - The whole settings file.
 * @param known - All settings that komorebi knows, for their defaults.
 * @returns What it uses, also for settings that the file doesn't have.
 */
export function readLook(whole: JsonValue, known: readonly Setting[]): Look {
  const find = lookUp(whole, known);
  const theme = valueAt(whole, ["theme"]);
  const themes = known.find(({ name }) => name === "theme")?.kind;

  // With a theme, komorebi ignores the single colours
  const colourOf = (role: string, ...path: string[]) => {
    const colour = theme === undefined ? toHex(find(...path) ?? "") : themeColour(theme, themes, role);
    return colour !== undefined && isHex(colour) ? colour : undefined;
  };
  const borderColour = (state: string) => colourOf(`${state}_border`, "border_colours", state);
  const pixels = (...path: string[]) => toNumber(find(...path)) ?? 0;
  const mode = find("stackbar", "mode");
  const family = find("stackbar", "tabs", "font_family");

  const isOn = find("border") !== false;
  const isThin = find("border_implementation") === "Windows";
  const border: BorderLook = {
    // Without borders, windows give up no space, but the line of Windows stays
    width: isOn ? pixels("border_width") : 0,
    offset: isOn ? pixels("border_offset") : 0,
    isThin,
    isRound: find("border_style") !== "Square",
    colours: {
      single: borderColour("single"),
      stack: borderColour("stack"),
      monocle: borderColour("monocle"),
      floating: borderColour("floating"),
      unfocused: borderColour("unfocused"),
    },
  };

  return {
    areBordersOff: !isOn,
    border: isOn || isThin ? border : undefined,
    tabs: {
      mode: mode === "Always" ? "always" : mode === "OnStack" ? "onStack" : "never",
      hasTitles: find("stackbar", "label") === "Title",
      width: pixels("stackbar", "tabs", "width"),
      height: pixels("stackbar", "height"),
      family: family === undefined ? undefined : toText(family),
      // komorebi takes 0 as not set
      size: pixels("stackbar", "tabs", "font_size") || undefined,
      background: colourOf("stackbar_background", "stackbar", "tabs", "background"),
      focused: colourOf("stackbar_focused_text", "stackbar", "tabs", "focused_text"),
      unfocused: colourOf("stackbar_unfocused_text", "stackbar", "tabs", "unfocused_text"),
    },
    isTransparent: find("transparency") === true,
    fadedOpacity: Math.min(OPAQUE, Math.max(0, pixels("transparency_alpha"))) / OPAQUE,
    hasUnknownColours: theme !== undefined && borderColour("single") === undefined,
  };
}

/**
 * Tells how much of a border can be seen. komorebi moves it away from the window by twice the offset, but
 * the space for it only grows by the offset once. So a large offset cuts it off, and a small one hides it behind the window.
 *
 * @param border - The border.
 * @returns The pixels that can be seen on each side.
 */
export function visibleWidth({ width, offset, isThin }: BorderLook): number {
  if (isThin) return 1;
  return Math.max(0, Math.min(width + 2 * offset, width + offset) - Math.max(0, 2 * offset));
}
