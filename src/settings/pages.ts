import type { Setting } from "../backend/generated/Setting";

/** A page with settings. */
export interface PageDefinition {
  /** Its title, also in the navigation. */
  readonly title: string;
  /** One sentence that says what it is for. */
  readonly summary: string;
  /** The names of its settings, in their order on the page. */
  readonly names: readonly string[];
}

/** Pages that belong together in the navigation. */
export interface PageGroup {
  /** The title above them. */
  readonly title: string;
  /** The pages. */
  readonly pages: readonly PageDefinition[];
}

/** The title of the page with the monitors and their workspaces. */
export const MONITORS = "Monitors";

/** The title of the page with the animations. */
export const ANIMATIONS = "Animations";

/** The pages for the settings that Dapple knows by name. All others are on the page "More". */
export const PAGE_GROUPS: readonly PageGroup[] = [
  {
    title: "Desktop",
    pages: [
      {
        title: MONITORS,
        summary: "Monitors, their workspaces, and the space around windows.",
        names: [
          "monitors",
          "layout_defaults",
          "default_workspace_padding",
          "default_container_padding",
          "global_work_area_offset",
          "display_index_preferences",
          "monitor_index_preferences",
        ],
      },
    ],
  },
  {
    title: "Windows",
    pages: [
      {
        title: "Rules",
        summary: "Which windows are treated in a different way.",
        names: [
          "ignore_rules",
          "manage_rules",
          "floating_applications",
          "tray_and_multi_window_applications",
          "layered_applications",
          "object_name_change_applications",
          "object_name_change_title_ignore_list",
          "slow_application_identifiers",
          "border_overflow_applications",
          "remove_titlebar_applications",
          "app_specific_configuration_path",
        ],
      },
      {
        title: "Behaviour",
        summary: "What happens when windows open, move, float or hide.",
        names: [
          "mouse_follows_focus",
          "window_container_behaviour",
          "unmanaged_window_operation_behaviour",
          "cross_monitor_move_behaviour",
          "cross_boundary_behaviour",
          "resize_delta",
          "float_override",
          "float_override_placement",
          "float_rule_placement",
          "toggle_float_placement",
          "floating_layer_behaviour",
          "floating_layer_placement",
          "floating_window_aspect_ratio",
          "window_hiding_behaviour",
          "window_handling_behaviour",
          "slow_application_compensation_time",
        ],
      },
    ],
  },
  {
    title: "Look",
    pages: [
      {
        title: "Borders",
        summary: "The frame that shows which window has the focus.",
        names: ["border", "border_width", "border_offset", "border_style", "border_implementation", "border_colours"],
      },
      { title: "Stackbar", summary: "The tabs above windows that share one place.", names: ["stackbar"] },
      {
        title: "Transparency",
        summary: "How far you can see through windows without the focus.",
        names: ["transparency", "transparency_alpha", "transparency_ignore_rules"],
      },
      { title: ANIMATIONS, summary: "Windows that glide instead of jumping.", names: ["animation"] },
      { title: "Theme", summary: "Colours for borders and tabs that fit together.", names: ["theme"] },
    ],
  },
];

/** The title of the page with the hotkeys. They are in another file than the settings. */
export const HOTKEYS = "Hotkeys";

/** The title of the page with the lines of the script that saving would change. The navigation doesn't have it. */
export const HOTKEY_REVIEW = "Review hotkeys";

/** The title of the page with everything that has no place on another one. */
export const MORE = "More";

/** The title of the page with the text of the file. */
export const FILE = "Settings file";

/** The title of the page with settings files that are kept under a name. */
export const PROFILES = "Profiles";

/** The title of the page with earlier versions of the file. */
export const BACKUPS = "Backups";

/** The title of the page for Dapple itself. */
export const PREFERENCES = "Preferences";

/** The title of the page that shows what saving would do. The navigation doesn't have it. */
export const REVIEW = "Review";

/**
 * Finds the page of a setting.
 *
 * @param name - The name of the outermost setting.
 * @returns The title of the page.
 */
export function pageOf(name: string): string {
  return PAGE_GROUPS.flatMap(({ pages }) => pages).find(({ names }) => names.includes(name))?.title ?? MORE;
}

/** The names of all settings that have a place on one of the pages. */
const PLACED = new Set(PAGE_GROUPS.flatMap(({ pages }) => pages).flatMap(({ names }) => names));

/** The settings of a page. */
export interface PageContent {
  /** The settings that komorebi knows. */
  readonly settings: readonly Setting[];
  /** Names in the file that komorebi doesn't know. */
  readonly unknown: readonly string[];
}

/**
 * Finds the settings of a page. One that the installed komorebi doesn't have is left out.
 *
 * @param page - The page.
 * @param all - All settings of komorebi.
 * @returns The settings in the order of the page.
 */
export function settingsOf(page: PageDefinition, all: readonly Setting[]): Setting[] {
  return page.names.flatMap((name) => all.find((setting) => setting.name === name) ?? []);
}

/**
 * Collects what has no place on another page, so that nothing is out of reach.
 *
 * @param all - All settings of komorebi.
 * @param used - The names in the settings file.
 * @returns The other settings, the outdated ones last, and names that komorebi doesn't know.
 */
export function otherSettings(all: readonly Setting[], used: readonly string[]): PageContent {
  const known = new Set(all.map(({ name }) => name));
  const others = all.filter(({ name }) => !PLACED.has(name));
  return {
    settings: [...others.filter((one) => !one.isOutdated), ...others.filter((one) => one.isOutdated)],
    unknown: used.filter((name) => !known.has(name) && name !== "$schema"),
  };
}
