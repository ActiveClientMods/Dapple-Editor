import AppWindow from "@lucide/svelte/icons/app-window";
import Blend from "@lucide/svelte/icons/blend";
import Ellipsis from "@lucide/svelte/icons/ellipsis";
import FileBraces from "@lucide/svelte/icons/file-braces";
import History from "@lucide/svelte/icons/history";
import Layers from "@lucide/svelte/icons/layers";
import Keyboard from "@lucide/svelte/icons/keyboard";
import ListFilter from "@lucide/svelte/icons/list-filter";
import Monitor from "@lucide/svelte/icons/monitor";
import Palette from "@lucide/svelte/icons/palette";
import PanelTop from "@lucide/svelte/icons/panel-top";
import Settings from "@lucide/svelte/icons/settings";
import Spline from "@lucide/svelte/icons/spline";
import Square from "@lucide/svelte/icons/square";
import type { Component } from "svelte";
import { ANIMATIONS, BACKUPS, FILE, HOTKEYS, MONITORS, PREFERENCES, PROFILES } from "../../settings/pages";

/** The picture of each page in the navigation. */
const ICONS: Readonly<Record<string, Component<{ size: string }>>> = {
  [MONITORS]: Monitor,
  [HOTKEYS]: Keyboard,
  Rules: ListFilter,
  Behaviour: AppWindow,
  Borders: Square,
  Stackbar: PanelTop,
  Transparency: Blend,
  [ANIMATIONS]: Spline,
  Theme: Palette,
  [PROFILES]: Layers,
  [BACKUPS]: History,
  [FILE]: FileBraces,
  [PREFERENCES]: Settings,
};

/**
 * Finds the picture of a page.
 *
 * @param title - The title of the page.
 * @returns Its icon. A page without one has three dots.
 */
export function iconOf(title: string): Component<{ size: string }> {
  return ICONS[title] ?? Ellipsis;
}
