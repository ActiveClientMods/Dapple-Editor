import { readFileSync } from "node:fs";
import { $, browser, expect } from "@wdio/globals";
import { SAMPLE, SETTINGS_FILE } from "../support/paths";

/**
 * Reads what the page with the text of the file shows.
 *
 * @returns The text with all changes.
 */
function shownText(): Promise<string> {
  return browser.execute(() =>
    Array.from(document.querySelectorAll("[role=region] pre"), (line) => line.textContent).join("\n"),
  );
}

describe("Given the settings that the app has opened", () => {
  const original = readFileSync(SAMPLE, "utf8").replaceAll("\r\n", "\n");

  describe("When the width of the border is changed", () => {
    it("Then only this number differs in the text, and the file is as before", async () => {
      await $("nav").$("button=Borders").click();
      const field = $("//li[.//code='border_width']//input");
      await field.setValue("7");
      await browser.keys("Tab");

      await expect($("nav [aria-current=page]")).toHaveText(expect.stringContaining("1"));
      await $("nav").$("button=Settings file").click();
      expect((await shownText()).trimEnd()).toBe(original.replace('"border_width": 4', '"border_width": 7').trimEnd());
      expect(readFileSync(SETTINGS_FILE).equals(readFileSync(SAMPLE))).toBe(true);
    });
  });

  describe("When the change is undone", () => {
    it("Then the text is the original again", async () => {
      await $("aria/Undo (Ctrl+Z)").click();

      await browser.waitUntil(async () => (await shownText()).trimEnd() === original.trimEnd());
      await expect($("aria/Undo (Ctrl+Z)")).toHaveAttribute("aria-disabled", "true");
    });
  });
});
