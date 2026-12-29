import { describe, expect, test } from "bun:test";
import { nameComparison, nameKind, readChoices, readRule, textOf, writeCondition } from "../../../src/settings/rules";
import { LAYOUT, RULE, THEME } from "../support/settings";

describe("Given the elements of a list", () => {
  describe("When they are rules", () => {
    test("Then the choices of a condition are known", () => {
      expect(readChoices(RULE)).toEqual({ kinds: ["Exe", "Title"], comparisons: ["Legacy", "Equals", "Contains"] });
    });
  });

  describe("When they are something else", () => {
    test("Then there are no choices", () => {
      expect(readChoices(LAYOUT)).toBeUndefined();
      expect(readChoices(THEME)).toBeUndefined();
    });
  });
});

describe("Given a rule in the file", () => {
  const player = { kind: "Exe", id: "a.exe", matching_strategy: "Equals" };

  describe("When it has one condition, with or without a list", () => {
    test("Then both are read in the same way", () => {
      const conditions = [{ kind: "Exe", comparison: "Equals", text: "a.exe" }];
      expect(readRule(player)).toEqual(conditions);
      expect(readRule([player])).toEqual(conditions);
      expect(conditions.map(writeCondition)).toEqual([player]);
    });
  });

  describe("When it doesn't say how to compare", () => {
    test("Then komorebi compares in the old way", () => {
      const conditions = [{ kind: "Exe", comparison: "Legacy", text: "a.exe" }];
      expect(readRule({ kind: "Exe", id: "a.exe" })).toEqual(conditions);
      expect(readRule({ kind: "Exe", id: "a.exe", matching_strategy: null })).toEqual(conditions);
    });
  });

  describe("When a part of it has another form", () => {
    test("Then nothing is guessed", () => {
      for (const strange of ["a.exe", null, { kind: "Exe" }, { ...player, matching_strategy: 1 }]) {
        expect(readRule(strange)).toBeUndefined();
        expect(readRule([player, strange])).toBeUndefined();
      }
    });
  });
});

describe("Given a name that Dapple has no words for", () => {
  describe("When it is shown", () => {
    test("Then it is split into its words", () => {
      expect(nameKind("ParentClass")).toBe("Parent Class");
      expect(nameComparison("SoundsLike")).toBe("sounds like");
    });
  });
});

describe("Given an open window", () => {
  describe("When a rule compares its path", () => {
    test("Then the text is unknown, as komorebi doesn't tell it", () => {
      const window = { title: "Song", exe: "player.exe", class: "Main" };
      expect(["Exe", "Class", "Title", "Path"].map((kind) => textOf(window, kind))).toEqual([
        "player.exe",
        "Main",
        "Song",
        undefined,
      ]);
    });
  });
});
