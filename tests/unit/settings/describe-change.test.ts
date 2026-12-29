import { describe, expect, test } from "bun:test";
import { describeValues, nameOf, writePath } from "../../../src/settings/describe-change";

describe("Given the way to a value", () => {
  describe("When it is shown", () => {
    test("Then it has a name in words and its place in the file", () => {
      const path = ["monitors", 0, "workspaces", 1, "layout_flip"];
      expect(nameOf(path)).toBe("Layout flip");
      expect(writePath(path)).toBe("monitors[0].workspaces[1].layout_flip");
      expect(nameOf(["ignore_rules", 1])).toBe("Ignore rules, number 2");
      expect(nameOf([])).toBe("The whole file");
    });
  });
});

describe("Given a change", () => {
  describe("When its values are shown", () => {
    test("Then a missing one is called so", () => {
      const change = { path: ["border"], before: null, after: true };
      expect(describeValues(change)).toEqual({ before: "Not set", after: "On" });
    });

    test("Then two lists of different lengths can be told apart", () => {
      const change = { path: ["programs"], before: ["a", "b"], after: ["b"] };
      expect(describeValues(change)).toEqual({ before: "2 entries", after: "1 entry" });
      expect(describeValues({ ...change, after: [] })).toEqual({ before: "2 entries", after: "Empty" });
    });

    test("Then a new list is described by what is in it", () => {
      const change = { path: ["programs"], before: null, after: ["a", "b"] };
      expect(describeValues(change)).toEqual({ before: "Not set", after: "a, b" });
    });
  });
});
