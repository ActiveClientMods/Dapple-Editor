import { describe, expect, test } from "bun:test";
import type { Setting } from "../../../src/backend/generated/Setting";
import type { JsonValue } from "../../../src/backend/generated/serde_json/JsonValue";
import { writePath } from "../../../src/settings/describe-change";
import { listSettings, search } from "../../../src/settings/search";
import { describeSetting, LAYOUT, RULE, THEME, WHOLE } from "../support/settings";

/** Settings with a workspace inside of a monitor, a theme and a rule. */
const SETTINGS: readonly Setting[] = [
  describeSetting("monitors", {
    kind: "list",
    fewest: null,
    most: null,
    item: {
      kind: "group",
      refusesOthers: false,
      settings: [describeSetting("layout", LAYOUT), describeSetting("wallpaper_path", { kind: "path" })],
    },
  }),
  describeSetting("border_width", WHOLE, { description: "How thick the frame is" }),
  describeSetting("focus_border", { kind: "switch" }),
  describeSetting("theme", THEME),
  describeSetting("ignore_rules", { kind: "list", fewest: null, most: null, item: RULE }),
  describeSetting("old_name", WHOLE, { isOutdated: true }),
];

/**
 * Searches in the settings above.
 *
 * @param query - The words.
 * @param whole - What the file has.
 * @returns The ways to what was found.
 */
function find(query: string, whole: JsonValue = {}): string[] {
  return search(listSettings(SETTINGS, whole), query).map(({ path }) => writePath(path));
}

describe("Given settings on several pages", () => {
  describe("When words are looked for", () => {
    test("Then names come before pages, and pages before explanations", () => {
      expect(find("border")).toEqual(["border_width", "focus_border"]);
      expect(find("Width BORDER")).toEqual(["border_width"]);
      expect(find("border_w")).toEqual(["border_width"]);
      expect(find("borders")).toEqual(["border_width"]);
      expect(find("thick")).toEqual(["border_width"]);
    });

    test("Then nothing is found with a word too much, or without any", () => {
      expect(find("border unicorn")).toEqual([]);
      expect(find("  ")).toEqual([]);
    });
  });

  describe("When a setting inside of a list is looked for", () => {
    test("Then the way leads into the first element, or to the list if it is empty", () => {
      expect(find("layout", { monitors: [{}, {}] })).toEqual(["monitors[0].layout"]);
      expect(find("layout")).toEqual(["monitors"]);
      expect(search(listSettings(SETTINGS, {}), "layout")[0]?.around).toEqual(["Monitors", "Monitors"]);
    });
  });

  describe("When a possible value is looked for", () => {
    test("Then its setting is found, but not through an outdated value", () => {
      expect(find("rows")).toEqual(["monitors"]);
      expect(find("hidden")).toEqual([]);
      expect(find("soft")).toEqual(["theme"]);
    });
  });

  describe("When a setting depends on a variant", () => {
    test("Then only the fields of the chosen one are found", () => {
      expect(find("colour", { theme: { palette: "Own", colour: "#fff" } })).toContain("theme.colour");
      expect(find("theme.colour", { theme: { palette: "Soft", name: "a" } })).toEqual([]);
      expect(find("palette", { theme: { palette: "Own", colour: "#fff" } })).toEqual([]);
    });
  });

  describe("When something is outdated, unknown or a part of a rule", () => {
    test("Then only what a page shows is found", () => {
      expect(find("old name")).toEqual([]);
      expect(find("old name", { old_name: 1 })).toEqual(["old_name"]);
      expect(find("my note", { my_note: 1 })).toEqual(["my_note"]);
      expect(find("matching strategy", { ignore_rules: [{ kind: "Exe", id: "a" }] })).toEqual([]);
    });
  });
});
