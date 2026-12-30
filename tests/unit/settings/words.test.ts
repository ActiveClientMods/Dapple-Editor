import { describe, expect, test } from "bun:test";
import {
  countsWindows,
  mention,
  nameEntry,
  nameVariants,
  splitWords,
  toPieces,
  toText,
  toWords,
} from "../../../src/settings/words";
import { perKind, WHOLE } from "../support/settings";

describe("Given the name of a setting", () => {
  describe("When it is shown", () => {
    test("Then it reads like words", () => {
      expect(toWords("border_width")).toBe("Border width");
      expect(toWords("fps")).toBe("Frames per second");
      expect(toWords("CubicBezier")).toBe("CubicBezier");
    });
  });
});

describe("Given a value", () => {
  describe("When it is shown", () => {
    test("Then a name is split into words, and only a text loses its quotes", () => {
      expect(splitWords("RightMainVerticalStack")).toBe("Right Main Vertical Stack");
      expect(splitWords("BSP")).toBe("BSP");
      expect(toText("Rows")).toBe("Rows");
      expect(toText({ a: "b" })).toBe('{"a":"b"}');
    });
  });
});

describe("Given a group whose names are numbers", () => {
  describe("When its entries are shown", () => {
    test("Then rules say that the numbers count windows, and all others stay numbers", () => {
      expect(countsWindows("layout_rules")).toBe(true);
      expect(nameEntry("layout_rules", "1")).toBe("From 1 window on");
      expect(nameEntry("layout_rules", "4")).toBe("From 4 windows on");
      expect(nameEntry("display_index_preferences", "4")).toBe("4");
    });
  });
});

describe("Given an explanation with marks for code", () => {
  describe("When it is shown", () => {
    test("Then the marks are gone and the code is known", () => {
      expect(toPieces("Has no effect if [`theme`] is set\nin the file\nOnly then")).toEqual([
        { text: "Has no effect if ", isCode: false },
        { text: "theme", isCode: true },
        { text: " is set in the file\nOnly then", isCode: false },
      ]);
    });
  });
});

describe("Given a value", () => {
  describe("When it is mentioned", () => {
    test("Then a few characters say what it is", () => {
      expect(mention(true)).toBe("On");
      expect(mention({ layout: "BSP", name: "write" })).toBe("write");
      expect(mention([0.3, 0.7])).toBe("0.3, 0.7");
      expect(mention([])).toBe("Empty");
      expect(mention({ workspaces: [{ name: "write" }, { name: "read" }] })).toBe("Workspaces: write, read");
      expect(mention({ left: 4, top: null })).toBe("Left: 4, Top: Nothing");
      expect(mention("x".repeat(100))).toBe(`${"x".repeat(60)}…`);
    });
  });
});

describe("Given a variant", () => {
  describe("When it is named", () => {
    test("Then its title counts, or its kind if there is none", () => {
      const variants = ["Predefined", null].map((title) => ({ title, description: null, kind: WHOLE }));
      expect(nameVariants(variants)).toEqual(["Predefined", "Number"]);
    });

    test("Then one value for all is told apart from one for each kind", () => {
      expect(nameVariants(perKind(WHOLE).variants)).toEqual(["One for each", "One for all"]);
    });
  });
});
