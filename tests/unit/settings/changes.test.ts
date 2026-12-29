import { describe, expect, test } from "bun:test";
import { findChanges } from "../../../src/settings/changes";

describe("Given two states of the settings", () => {
  describe("When nothing differs", () => {
    test("Then there is no change", () => {
      expect(findChanges({ a: 1, b: [1] }, { b: [1], a: 1 })).toEqual([]);
    });
  });

  describe("When settings differ, were added and removed", () => {
    test("Then each of them is one change with its whole path", () => {
      expect(
        findChanges(
          { width: 4, colours: { single: "#fff", stack: "#000" }, old: true },
          { width: 4, colours: { single: "#eee", stack: "#000" }, offset: 2 },
        ),
      ).toEqual([
        { path: ["colours", "single"], before: "#fff", after: "#eee" },
        { path: ["old"], before: true, after: undefined },
        { path: ["offset"], before: undefined, after: 2 },
      ]);
    });
  });

  describe("When something in a list differs", () => {
    test("Then the change is inside of the list, and a list of another length counts as one change", () => {
      expect(findChanges({ list: [{ a: 1 }, { a: 2 }] }, { list: [{ a: 1 }, { a: 3 }] })).toEqual([
        { path: ["list", 1, "a"], before: 2, after: 3 },
      ]);
      expect(findChanges({ list: [1, 2] }, { list: [2] })).toEqual([{ path: ["list"], before: [1, 2], after: [2] }]);
    });
  });
});
