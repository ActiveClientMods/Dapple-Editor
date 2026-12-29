import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { $, browser, expect } from "@wdio/globals";
import { expectReview, writeBorderWidth } from "../support/fields";
import { BACKUPS, LOG, SAMPLE, SETTINGS, SETTINGS_FILE } from "../support/paths";

/** The invented settings as they were before the app changed them. */
const original = readFileSync(SAMPLE, "utf8");

/**
 * Lets the window compare the file with the disk, as when the user comes back from another program.
 */
async function comeBack(): Promise<void> {
  await browser.execute(() => window.dispatchEvent(new Event("focus")));
}

describe("Given the settings that the app has opened", () => {
  describe("When the width of the border is changed, reviewed and saved", () => {
    it("Then exactly this number differs in the file, and nothing is left next to it", async () => {
      const before = readdirSync(SETTINGS);
      await writeBorderWidth(7);
      await $("button=Review 1 change").click();
      await expect($("[role=region]")).toHaveText(expect.stringContaining('"border_width": 7'));
      await $("button=Save").click();

      await expect($("footer")).toHaveText(expect.stringContaining("Saved. komorebi reads the file again by itself."));
      expect(readFileSync(SETTINGS_FILE, "utf8")).toBe(original.replace('"border_width": 4', '"border_width": 7'));
      expect(readdirSync(SETTINGS)).toEqual(before);
    });

    it("Then the version from before is kept", () => {
      const backups = readdirSync(BACKUPS, { recursive: true, withFileTypes: true }).filter((entry) => entry.isFile());
      const contents = backups.map((entry) => readFileSync(resolve(entry.parentPath, entry.name), "utf8"));
      expect(contents).toContain(original);
    });
  });

  describe("When the save is taken back", () => {
    it("Then the file has the same bytes as before", async () => {
      await $("button=Bring the old version back").click();
      await expect($("footer")).toHaveText(expect.stringContaining("Restored."));
      expect(readFileSync(SETTINGS_FILE).equals(readFileSync(SAMPLE))).toBe(true);
    });
  });

  describe("When the saved version is restored from the list", () => {
    it("Then it is compared first, and then it is in the file", async () => {
      await $("nav").$("button=Backups").click();
      const newest = $("main li:first-child");
      await newest.$("[aria-expanded]").click();
      await expect(newest.$("[role=region]")).toHaveText(expect.stringContaining('"border_width": 7'));
      await newest.$("button=Restore").click();
      await browser.waitUntil(() => readFileSync(SETTINGS_FILE, "utf8").includes('"border_width": 7'));
    });
  });

  describe("When komorebi refuses a change", () => {
    it("Then its reason is shown, and the file is as before", async () => {
      const before = readFileSync(SETTINGS_FILE, "utf8");
      await $("nav").$("button*=More").click();
      const field = $("//div[code='a_setting_that_nobody_knows' or .//code='a_setting_that_nobody_knows']//textarea");
      await field.setValue('"komorebi refuses this"');
      await browser.keys("Tab");
      await expectReview("Review 1 change");
      await $("button=Save").click();

      await expect($("footer [role=alert]")).toHaveText(expect.stringContaining("an invented reason"));
      expect(readFileSync(SETTINGS_FILE, "utf8")).toBe(before);
      expect(readdirSync(SETTINGS).filter((name) => name.endsWith(".tmp"))).toEqual([]);
      await $("aria/Undo (Ctrl+Z)").click();
      await expectReview("Review");
    });
  });

  describe("When another program changes the file and nothing waits here", () => {
    it("Then the window shows the new content", async () => {
      writeFileSync(SETTINGS_FILE, original.replace('"border_width": 4', '"border_width": 5'));
      await comeBack();

      await $("nav").$("button*=Borders").click();
      await expect($("//li[.//code='border_width']//input")).toHaveValue("5");
    });
  });

  describe("When another program changes the file while a change waits", () => {
    it("Then nothing is overwritten, and both changes are in the file in the end", async () => {
      await writeBorderWidth(9);
      await expectReview("Review 1 change");
      const theirs = original
        .replace('"border_width": 4', '"border_width": 5')
        .replace('"border_offset": 0', '"border_offset": 2 /* theirs */');
      writeFileSync(SETTINGS_FILE, theirs);

      await $("button=Save").click();

      await expect($("button=Load it and apply my changes again")).toBeDisplayed();
      expect(readFileSync(SETTINGS_FILE, "utf8")).toBe(theirs);
      await $("button=Load it and apply my changes again").click();
      await expect($("button=Keep editing")).not.toBeExisting();
      await $("button=Save").click();
      await expect($("footer")).toHaveText(expect.stringContaining("Saved."));
      expect(readFileSync(SETTINGS_FILE, "utf8")).toBe(theirs.replace('"border_width": 5', '"border_width": 9'));
    });
  });

  describe("When all of this is over", () => {
    it("Then the log knows that the file was saved, but no setting", () => {
      const log = readFileSync(LOG, "utf8");
      expect(log).toContain("Saved the settings file");
      for (const secret of ["border", "refuses this", "invented-player", "komorebi.json"])
        expect(log).not.toContain(secret);
    });
  });
});
