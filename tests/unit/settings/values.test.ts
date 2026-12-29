import { describe, expect, test } from "bun:test";
import { isSame, valueAt } from "../../../src/settings/values";

const file = { monitors: [{ name: "left", padding: null }], border: false };

describe("Given settings", () => {
  describe("When a value is looked for", () => {
    test("Then it is found through names and positions", () => {
      expect(valueAt(file, ["monitors", 0, "name"])).toBe("left");
      expect(valueAt(file, ["border"])).toBe(false);
      expect(valueAt(file, [])).toEqual(file);
    });

    test("Then nothing is found where nothing is, and null counts as nothing", () => {
      expect(valueAt(file, ["monitors", 1, "name"])).toBeUndefined();
      expect(valueAt(file, ["monitors", 0, "padding"])).toBeUndefined();
      expect(valueAt(file, ["border", "width"])).toBeUndefined();
      expect(valueAt(file, ["toString"])).toBeUndefined();
    });
  });
});

describe("Given two values", () => {
  describe("When they are compared", () => {
    test("Then the order of names doesn't matter, but everything else does", () => {
      expect(isSame({ a: 1, b: [1, { c: null }] }, { b: [1, { c: null }], a: 1 })).toBeTrue();
      expect(isSame({ a: 1 }, { a: 1, b: 2 })).toBeFalse();
      expect(isSame({ a: 1 }, { b: 1 })).toBeFalse();
      expect(isSame([1, 2], [2, 1])).toBeFalse();
      expect(isSame([], {})).toBeFalse();
      expect(isSame(undefined, null)).toBeFalse();
    });
  });
});
