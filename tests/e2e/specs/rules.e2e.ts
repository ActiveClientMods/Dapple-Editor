import { readFileSync } from "node:fs";
import { $, browser, expect } from "@wdio/globals";
import { expectReview } from "../support/fields";
import { SAMPLE, SETTINGS_FILE } from "../support/paths";

/** The last lines of the rules in the invented settings. */
const END = '"matching_strategy": "Regex" }\r\n\t\t]';

describe("Given the settings that the app has opened", () => {
  const original = readFileSync(SAMPLE, "utf8");

  describe("When a rule is written, finished with Enter and saved", () => {
    it("Then the file has one more rule, and nothing else differs", async () => {
      await $("nav").$("button*=Rules").click();
      const list = $("//li[.//code='ignore_rules']");
      await list.$("button=Add rule").click();
      await browser.keys("invented-notes.exe");
      await browser.keys("Enter");
      await expect(list.$("button=Add rule")).toBeFocused();
      await expectReview("Review 1 change");
      await $("button=Save").click();
      await expect($("footer")).toHaveText(expect.stringContaining("Saved."));

      const rule = '{ "kind": "Exe", "id": "invented-notes.exe", "matching_strategy": "Equals" }';
      expect(readFileSync(SETTINGS_FILE, "utf8")).toBe(original.replace(END, `${END},\r\n\t\t${rule}`));
    });
  });
});
