import { describe, expect, test } from "bun:test";
import { Place } from "../../../src/state/place.svelte";

describe("Given the page that is shown", () => {
  describe("When a setting is asked for", () => {
    test("Then its page is shown and leads to it, until another page is opened", () => {
      const place = new Place();
      place.show(["border_colours", "single"]);
      expect([place.page, place.target, place.visit]).toEqual(["Borders", ["border_colours", "single"], 1]);
      place.open("Rules");
      expect([place.page, place.target, place.visit]).toEqual(["Rules", [], 2]);
    });
  });

  describe("When a name without a page or the whole file is asked for", () => {
    test("Then the page for it is shown", () => {
      const place = new Place();
      place.show(["my_note"]);
      expect(place.page).toBe("More");
      place.show([]);
      expect(place.page).toBe("Settings file");
    });
  });

  describe("When the same page is opened again", () => {
    test("Then it stays as it is", () => {
      const place = new Place();
      place.open("Monitors");
      expect(place.visit).toBe(0);
    });
  });
});
