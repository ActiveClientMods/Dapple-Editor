import { readFileSync } from "node:fs";
import { $, $$, browser, expect } from "@wdio/globals";
import { choose } from "../support/fields";
import { LOG, SAMPLE, SETTINGS_FILE } from "../support/paths";

describe("Given two connected monitors", () => {
  const original = readFileSync(SAMPLE, "utf8");

  describe("When the page with the monitors opens", () => {
    it("Then they stand as on the desk, the second one on the left", async () => {
      await expect($$("[aria-label='Connected monitors'] button")).toBeElementsArrayOfSize(2);
      const first = await $("button*=Monitor 1").getLocation("x");
      const second = await $("button*=Monitor 2").getLocation("x");
      expect(second).toBeLessThan(first);
    });
  });

  describe("When the layout of the second monitor is changed and saved", () => {
    it("Then only this word differs in the file", async () => {
      await $("button*=Monitor 2").click();
      await $("button*=Workspaces").click();
      await $("button*=1. side").click();
      await choose("layout", "Columns");
      await $("button=Save").click();

      const expected = original.replace('"layout": "Rows"', '"layout": "Columns"');
      await browser.waitUntil(() => readFileSync(SETTINGS_FILE, "utf8") === expected);
    });

    it("Then the log has no title of a window", () => {
      const log = readFileSync(LOG, "utf8");
      expect(log).toContain("Dapple started");
      expect(log).not.toMatch(/title/i);
      expect(log).not.toContain("invented-player");
    });
  });
});
