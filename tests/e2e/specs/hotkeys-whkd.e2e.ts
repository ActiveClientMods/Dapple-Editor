import { copyFileSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { $, browser, expect } from "@wdio/globals";
import { expectReview } from "../support/fields";
import { LOG, SAMPLE_WHKDRC, SCRIPT, WHKDRC } from "../support/paths";

/**
 * Reads the file on the disk.
 *
 * @returns Its text.
 */
function file(): string {
  return readFileSync(WHKDRC, "utf8");
}

/** Saves and waits until the lower edge says that it happened. */
async function save(): Promise<void> {
  await $("button=Save").click();
  await expect($("footer")).toHaveText(expect.stringContaining("Saved. whkd isn't running with this file."));
}

describe("Given an invented file for whkd and no script", () => {
  let expected = readFileSync(SAMPLE_WHKDRC, "utf8");

  before(async () => {
    rmSync(SCRIPT);
    copyFileSync(SAMPLE_WHKDRC, WHKDRC);
    await browser.refresh();
  });

  after(() => {
    rmSync(WHKDRC);
  });

  describe("When the page with the hotkeys is opened", () => {
    it("Then its hotkeys are there and the file is as before", async () => {
      await $("nav").$("button*=Hotkeys").click();
      await expect($("h2=Focus")).toBeDisplayed();
      await expect($("//li[.//button[@aria-label='Remove Alt + L']]")).toHaveText(
        expect.stringContaining("focus right"),
      );
      await expect($("footer")).toHaveText(expect.stringContaining("whkdrc"));
      expect(file()).toBe(expected);
    });
  });

  describe("When a hotkey gets other keys and is saved", () => {
    it("Then only its keys differ, and the columns stay", async () => {
      const row = $("//li[.//button[@aria-label='Remove Alt + L']]");
      await row.$("button[aria-expanded]").click();
      await row.$("input[aria-labelledby$='-keys']").setValue("ctrl+alt+enter");
      await browser.keys("Tab");
      await expectReview("Review 1 change");
      await save();
      expected = expected.replace("alt + l               :", "ctrl + alt + return   :");
      expect(file()).toBe(expected);
    });
  });

  describe("When a hotkey does something else in each program and is saved", () => {
    it("Then the file has one line for each of them", async () => {
      const row = $("//li[.//button[@aria-label='Remove Alt + M']]");
      await row.$("button[aria-expanded]").click();
      await row.$("label*=By program").click();
      await row.$("textarea").setValue("Default : komorebic minimize\nInvented Game : Ignore");
      await browser.keys("Tab");
      await expectReview("Review 1 change");
      await save();
      const ending = expected.includes("\r\n") ? "\r\n" : "\n";
      const lines = ["alt + m [", "    Default : komorebic minimize", "    Invented Game : Ignore", "]"];
      // whkd only reads them above all others
      expected = expected.replace(`alt + m               : komorebic minimize${ending}`, "");
      const above = `    Invented Game : Ignore${ending}]${ending}`;
      expected = expected.replace(above, above + lines.join(ending) + ending);
      expect(file()).toBe(expected);
    });
  });

  describe("When the file has a line that whkd can't read", () => {
    it("Then it is shown with the others, and one click corrects it", async () => {
      const wrong = expected.replace("f9 : ", "enter : dir # A note\nf9 : ");
      writeFileSync(WHKDRC, wrong);
      await $("button=Read again").click();
      await expect($("h2=Lines that whkd can't read")).toBeDisplayed();
      await expect($("//button[@aria-label='Remove F9']")).toExist();
      await $("button=Correct it").click();
      await expect($("//button[@aria-label='Remove Enter']")).toExist();
      await save();
      expected = wrong.replace("enter : dir", "return : dir");
      expect(file()).toBe(expected);
    });
  });

  describe("When a command would stop all hotkeys", () => {
    it("Then it is refused with the reason, and nothing is changed", async () => {
      const row = $("//li[.//button[@aria-label='Remove F9']]");
      await row.$("button[aria-expanded]").click();
      await row.$("textarea").setValue("Write-Output 'open");
      await browser.keys("Tab");
      await expect(row).toHaveText(expect.stringContaining("no hotkey would work any more"));
      await expect($("button=Review")).toBeDisplayed();
      expect(file()).toBe(expected);
    });
  });

  describe("When all of this is done", () => {
    it("Then the log has nothing from the file", () => {
      const log = readFileSync(LOG, "utf8");
      expect(log).not.toMatch(/invented-terminal|Invented Game|resize-axis/);
    });
  });
});
