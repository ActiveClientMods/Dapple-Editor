import { describe, expect, test } from "bun:test";
import type { JsonObject } from "../../../src/settings/values";
import { type BorderLook, readLook, visibleWidth } from "../../../src/settings/look";
import { describeSetting, WHOLE } from "../support/settings";
import { inventThemes } from "../support/themes";

/** What komorebi says about the settings below. */
const KNOWN = [describeSetting("theme", inventThemes()), describeSetting("border_width", WHOLE, { default: 6 })];

/**
 * Reads the look of a file.
 *
 * @param whole - The settings.
 * @returns The look.
 */
const lookOf = (whole: JsonObject) => readLook(whole, KNOWN);

describe("Given a file without any settings for the look", () => {
  describe("When it is read", () => {
    test("Then it has the defaults of the schema, and otherwise those that were measured", () => {
      const { border, tabs, isTransparent } = lookOf({});
      expect(border).toMatchObject({ width: 6, offset: -1, isThin: false, isRound: true });
      expect(border?.colours).toEqual({
        single: "#42a5f5",
        stack: "#00a542",
        monocle: "#ff3399",
        floating: "#f5f5a5",
        unfocused: "#808080",
      });
      expect(tabs).toMatchObject({ mode: "never", hasTitles: false, width: 200, height: 40, background: "#333333" });
      expect(isTransparent).toBeFalse();
    });
  });
});

describe("Given a file with settings for the look", () => {
  describe("When single settings are there", () => {
    test("Then they count, and the others keep their default", () => {
      const { border, tabs, isTransparent, fadedOpacity } = lookOf({
        border_colours: { single: { r: 255, g: 0, b: 16 } },
        border_style: "Square",
        stackbar: { mode: "OnStack", label: "Title", tabs: { font_size: 0, font_family: "Consolas" } },
        transparency: true,
        transparency_alpha: 51,
      });
      expect(border?.colours).toMatchObject({ single: "#ff0010", stack: "#00a542" });
      expect(border?.isRound).toBeFalse();
      expect(tabs).toMatchObject({ mode: "onStack", hasTitles: true, size: undefined, family: "Consolas", width: 200 });
      expect([isTransparent, fadedOpacity]).toEqual([true, 0.2]);
    });

    test("Then a transparency that is off doesn't count, and neither do borders", () => {
      expect(lookOf({ transparency_alpha: 10 }).isTransparent).toBeFalse();
      expect(lookOf({ border: false }).border).toBeUndefined();
    });

    test("Then the thin line of Windows stays without borders, but takes no space", () => {
      const off = { border: false, border_implementation: "Windows", border_width: 8, border_offset: 2 };
      expect(lookOf(off).border).toMatchObject({ width: 0, offset: 0, isThin: true, colours: { single: "#42a5f5" } });
      expect(lookOf({ ...off, border: true }).border).toMatchObject({ width: 8, offset: 2, isThin: true });
    });

    test("Then something that is no colour is left out", () => {
      expect(lookOf({ border_colours: { single: "url(x)" } }).border?.colours.single).toBeUndefined();
    });
  });

  describe("When there is a theme", () => {
    test("Then its colours replace the single ones", () => {
      const { border, tabs, hasUnknownColours } = lookOf({
        border_colours: { single: "#ffffff" },
        theme: { palette: "Catppuccin", name: "Mocha", stack_border: "Red" },
      });
      expect(border?.colours).toMatchObject({ single: "#89b4fa", stack: "#f38ba8" });
      expect(tabs.background).toBe("#1e1e2e");
      expect(hasUnknownColours).toBeFalse();
    });

    test("Then an own palette is read from the file", () => {
      const theme = { palette: "Custom", colours: { base_0d: "#123456" } };
      expect(lookOf({ theme }).border?.colours.single).toBe("#123456");
    });

    test("Then the colours of a theme with only a name are unknown", () => {
      const { border, hasUnknownColours } = lookOf({ theme: { palette: "Base16", name: "Quiet" } });
      expect(border?.colours.single).toBeUndefined();
      expect(hasUnknownColours).toBeTrue();
    });
  });
});

describe("Given a border", () => {
  const visible = (border: Partial<BorderLook>) =>
    visibleWidth({ width: 8, offset: 0, isThin: false, isRound: true, colours: lookColours(), ...border });

  /**
   * Takes any colours, as they don't matter here.
   *
   * @returns The colours.
   */
  function lookColours(): BorderLook["colours"] {
    return { single: "", stack: "", monocle: "", floating: "", unfocused: "" };
  }

  describe("When its offset changes", () => {
    test("Then as much of it can be seen as was measured", () => {
      expect(visible({})).toBe(8);
      expect(visible({ offset: -3 })).toBe(2);
      expect(visible({ width: 20, offset: 10 })).toBe(10);
      expect(visible({ width: 20, offset: -10 })).toBe(0);
      expect(visible({ offset: 10 })).toBe(0);
    });
  });

  describe("When Windows draws it", () => {
    test("Then it is always a thin line", () => {
      expect(visible({ isThin: true, offset: 10 })).toBe(1);
    });
  });
});
