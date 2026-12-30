import { readFileSync } from "node:fs";
import { $, browser, expect } from "@wdio/globals";
import { expectReview } from "../support/fields";
import { LOG, SAMPLE_SCRIPT, SCRIPT } from "../support/paths";

/**
 * Reads the script on the disk.
 *
 * @returns Its text.
 */
function script(): string {
  return readFileSync(SCRIPT, "utf8");
}

/** Saves and waits until the lower edge says that it happened. */
async function save(): Promise<void> {
  await $("button=Save").click();
  await expect($("footer")).toHaveText(expect.stringContaining("Saved."));
}

describe("Given an invented script with hotkeys", () => {
  let expected = readFileSync(SAMPLE_SCRIPT, "utf8");

  describe("When its page is opened", () => {
    it("Then the hotkeys are there and the script is as before", async () => {
      await $("nav").$("button*=Hotkeys").click();
      await expect($("h2=Focus")).toBeDisplayed();
      await expect($("//li[.//button[@aria-label='Remove Alt + L']]")).toHaveText(
        expect.stringContaining("focus right"),
      );
      await expect($("footer")).toHaveText(expect.stringContaining("komorebi.ahk"));
      expect(script()).toBe(expected);
    });
  });

  describe("When a hotkey gets other keys and another direction and is saved", () => {
    it("Then only its line differs", async () => {
      const row = $("//li[.//button[@aria-label='Remove Alt + L']]");
      await row.$("button[aria-expanded]").click();
      await row.$("input[aria-labelledby$='-keys']").setValue("ctrl+alt+k");
      await browser.keys("Tab");
      await expectReview("Review 1 change");
      const changed = $("//li[.//button[@aria-label='Remove Ctrl + Alt + K']]");
      await expect(changed.$("//*[text()='Operation direction']")).toBeDisplayed();
      // The driver can't choose from a list that belongs to the page
      await browser.execute(
        (select: HTMLSelectElement) => {
          select.value = "2";
          select.dispatchEvent(new Event("change", { bubbles: true }));
        },
        (await changed.$("select").getElement()) as unknown as HTMLSelectElement,
      );
      await expect(changed.$("button[aria-expanded]")).toHaveText(expect.stringContaining("focus up"));
      await save();
      expected = expected.replace('!l:: Komorebic("focus right")', '^!k:: Komorebic("focus up")');
      expect(script()).toBe(expected);
    });
  });

  describe("When a hotkey is added with a command from the list", () => {
    it("Then the script has one more line in this group", async () => {
      await $("button[aria-label='Add hotkey to Windows']").click();
      const form = $("[aria-label='New hotkey in Windows']");
      await form.$("input[aria-labelledby$='-keys']").setValue("Win + F5");
      await form.$("[role='combobox']").click();
      await browser.keys("monocle");
      await browser.keys("Enter");
      await expect(form.$("button=Add")).toHaveAttribute("aria-disabled", "false");
      await form.$("button=Add").click();
      await expect($("button[aria-label='Remove Win + F5']")).toBeDisplayed();
      await save();
      const before = '!Enter:: Run("invented-terminal.exe")\r\n';
      expected = expected.replace(before, `${before}#F5:: Komorebic("toggle-monocle")\r\n`);
      expect(script()).toBe(expected);
    });
  });

  describe("When AutoHotkey refuses the new code", () => {
    it("Then the script stays as it is, and the reason names the line", async () => {
      const row = $("//li[.//button[@aria-label='Remove Alt + O']]");
      await row.$("button[aria-expanded]").click();
      await row.$("textarea").setValue('Beep("AutoHotkey refuses this")');
      await browser.keys("Tab");
      await expectReview("Review 1 change");
      await $("button=Save").click();
      await expect($("footer")).toHaveText(expect.stringMatching(/mistake in line \d+: An invented reason/));
      expect(script()).toBe(expected);
    });
  });

  describe("When the first backup is restored", () => {
    it("Then every byte is as it was at the start", async () => {
      await $("button[aria-label='Undo (Ctrl+Z)']").click();
      await expect($("button=Review")).toBeDisplayed();
      await $("//li[contains(., 'First backup')]//button[text()='Restore']").click();
      await expect($("footer")).toHaveText(expect.stringContaining("Restored."));
      expect(script()).toBe(readFileSync(SAMPLE_SCRIPT, "utf8"));
    });
  });

  describe("When all of this is done", () => {
    it("Then the log has nothing from the script", () => {
      const log = readFileSync(LOG, "utf8");
      expect(log).toContain("Saved the script with hotkeys");
      expect(log).not.toMatch(/invented-terminal|toggle-monocle|refuses this/);
    });
  });
});
