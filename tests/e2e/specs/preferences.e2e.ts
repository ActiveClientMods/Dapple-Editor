import { readFileSync } from "node:fs";
import { $, browser, expect } from "@wdio/globals";
import { PREFERENCES, SAMPLE, SETTINGS_FILE } from "../support/paths";

/**
 * Asks the browser in the window which colours it uses.
 *
 * @returns Whether they are the dark ones.
 */
function isDark(): Promise<boolean> {
  return browser.execute(() => matchMedia("(prefers-color-scheme: dark)").matches);
}

/**
 * Chooses the colours of the window and waits until it has them.
 *
 * @param name - The text of the choice.
 * @param dark - Whether they are dark.
 */
async function choose(name: string, dark: boolean): Promise<void> {
  await $(`//label[normalize-space()='${name}']`).click();
  await browser.waitUntil(async () => (await isDark()) === dark, { timeoutMsg: `The window isn't ${name}.` });
}

describe("Given the page for Dapple itself", () => {
  after(async () => {
    await $("//label[normalize-space()='Like Windows']").click();
  });

  describe("When dark and then light is chosen", () => {
    it("Then the window follows at once, the choice is kept, and the settings file stays as it was", async () => {
      await $("button=Preferences").click();
      await choose("Dark", true);
      expect(JSON.parse(readFileSync(PREFERENCES, "utf8"))).toMatchObject({ appearance: "dark" });
      await choose("Light", false);
      expect(JSON.parse(readFileSync(PREFERENCES, "utf8"))).toMatchObject({ appearance: "light" });
      expect(readFileSync(SETTINGS_FILE).equals(readFileSync(SAMPLE))).toBe(true);
    });
  });
});
