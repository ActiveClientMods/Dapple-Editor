import { describe, expect, test } from "bun:test";
import type { Kind } from "../../../src/backend/generated/Kind";
import { completeEdit } from "../../../src/settings/complete-edit";
import { describeSetting, EDGES, THEME, WHOLE } from "../support/settings";

const offset = describeSetting("offset", EDGES);
const monitor: Kind = {
  kind: "group",
  refusesOthers: false,
  settings: [offset, describeSetting("name", { kind: "text" }, { isRequired: true })],
};
const file: Kind = {
  kind: "group",
  refusesOthers: false,
  settings: [
    offset,
    describeSetting("width", WHOLE),
    describeSetting("theme", THEME),
    describeSetting("monitors", { kind: "list", item: monitor, fewest: null, most: null }),
  ],
};

describe("Given a group that isn't in the file", () => {
  describe("When one setting in it changes", () => {
    test("Then the change adds the group with everything it needs", () => {
      expect(completeEdit(file, {}, ["offset", "top"], 5)).toEqual({
        kind: "set",
        path: ["offset"],
        value: { left: 0, top: 5 },
      });
      expect(completeEdit(file, { offset: null }, ["offset", "top"], 5).path).toEqual(["offset"]);
    });

    test("Then this also works deep inside of a list", () => {
      const current = { monitors: [{ name: "a" }, { name: "b" }] };
      expect(completeEdit(file, current, ["monitors", 1, "offset", "left"], 3)).toEqual({
        kind: "set",
        path: ["monitors", 1, "offset"],
        value: { left: 3, top: 0 },
      });
    });
  });
});

describe("Given a group that is in the file", () => {
  describe("When one setting in it changes", () => {
    test("Then the change touches nothing else", () => {
      expect(completeEdit(file, { offset: { left: 1, top: 2 } }, ["offset", "top"], 5)).toEqual({
        kind: "set",
        path: ["offset", "top"],
        value: 5,
      });
      expect(completeEdit(file, {}, ["width"], 5)).toEqual({ kind: "set", path: ["width"], value: 5 });
    });
  });
});
