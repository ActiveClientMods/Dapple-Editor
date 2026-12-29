import { describe, expect, test } from "bun:test";
import { otherSettings, PAGE_GROUPS, settingsOf } from "../../../src/settings/pages";
import { describeSetting, WHOLE } from "../support/settings";

const pages = PAGE_GROUPS.flatMap(({ pages }) => pages);
const all = ["border_width", "invented_old", "border", "invented_new"].map((name) =>
  describeSetting(name, WHOLE, { isOutdated: name === "invented_old" }),
);

describe("Given all pages", () => {
  describe("When their settings are collected", () => {
    test("Then no setting is on two pages", () => {
      const names = pages.flatMap(({ names }) => names);
      expect(new Set(names).size).toBe(names.length);
    });
  });
});

describe("Given the settings of the installed komorebi", () => {
  describe("When a page is shown", () => {
    test("Then it has those that exist, in the order of the page", () => {
      const borders = pages.find(({ title }) => title === "Borders");
      expect(settingsOf(borders ?? { title: "", summary: "", names: [] }, all).map(({ name }) => name)).toEqual([
        "border",
        "border_width",
      ]);
    });
  });

  describe("When the page for all others is shown", () => {
    test("Then nothing is out of reach, and what is outdated comes last", () => {
      const others = otherSettings(all, ["$schema", "border", "misspelled"]);
      expect(others.settings.map(({ name }) => name)).toEqual(["invented_new", "invented_old"]);
      expect(others.unknown).toEqual(["misspelled"]);
    });
  });
});
