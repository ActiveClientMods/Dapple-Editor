import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { $, $$, browser, expect } from "@wdio/globals";
import { expectReview, writeBorderWidth } from "../support/fields";
import { LOG, PROFILES, SAMPLE, SETTINGS_FILE } from "../support/paths";

/** The invented settings as they were before the app changed them. */
const original = readFileSync(SAMPLE);

/**
 * Keeps the settings as a profile.
 *
 * @param name - The name of the profile.
 */
async function add(name: string): Promise<void> {
  await $("nav").$("button*=Profiles").click();
  await $("main form input").setValue(name);
  await browser.keys("Enter");
  await expect(row(name)).toHaveText(expect.stringContaining("In use"));
}

/**
 * Finds the row of a profile.
 *
 * @param name - The name of the profile.
 * @returns The row.
 */
function row(name: string): ReturnType<typeof $> {
  return $(`main li[data-name="${name}"]`);
}

describe("Given settings that were kept as two profiles", () => {
  before(async () => {
    await add("Work");
    await writeBorderWidth(7);
    await expectReview("Review 1 change");
    await $("button=Save").click();
    await expect($("footer")).toHaveText(expect.stringContaining("Saved."));
    await add("Games");
  });

  describe("When the first one is compared and used", () => {
    it("Then the file has the same bytes as when it was kept", async () => {
      expect(readFileSync(resolve(PROFILES, "Work.json")).equals(original)).toBe(true);
      expect(readFileSync(SETTINGS_FILE).equals(original)).toBe(false);
      await row("Work").$("[aria-expanded]").click();
      await expect(row("Work").$("[role=region]")).toHaveText(expect.stringContaining('"border_width": 4'));

      await row("Work").$("button=Use").click();

      await expect($("footer")).toHaveText(expect.stringContaining('"Work" is in use now.'));
      expect(readFileSync(SETTINGS_FILE).equals(original)).toBe(true);
      await expect(row("Work")).toHaveText(expect.stringContaining("In use"));
      await expect(row("Games")).not.toHaveText(expect.stringContaining("In use"));
    });
  });

  describe("When the switch is taken back", () => {
    it("Then the other one is in use again", async () => {
      await $("button=Bring the old version back").click();
      await expect(row("Games")).toHaveText(expect.stringContaining("In use"));
      expect(readFileSync(SETTINGS_FILE, "utf8")).toContain('"border_width": 7');
    });
  });

  describe("When one is renamed", () => {
    it("Then it has the new name, and its button has the focus", async () => {
      await $("aria/Rename: Games").click();
      await $("main li form input").setValue("Play");
      await $("button=Rename").click();
      await expect(row("Play")).toHaveText(expect.stringContaining("In use"));
      await expect($("aria/Rename: Play")).toBeFocused();
      await expect($$("main li[data-name]")).toBeElementsArrayOfSize(2);
    });
  });

  describe("When komorebi would refuse a profile that somebody put there", () => {
    it("Then the reason is shown, and the file stays", async () => {
      const before = readFileSync(SETTINGS_FILE);
      mkdirSync(PROFILES, { recursive: true });
      writeFileSync(resolve(PROFILES, "Theirs.json"), '{ "border_width": "wide" }');
      await $("nav").$("button*=Backups").click();
      await $("nav").$("button*=Profiles").click();

      await row("Theirs").$("button=Use").click();

      await expect($("footer [role=alert]")).toHaveText(expect.stringContaining('"Theirs" can\'t be used.'));
      expect(readFileSync(SETTINGS_FILE).equals(before)).toBe(true);
    });
  });

  describe("When the log is read afterwards", () => {
    it("Then it has no name of a profile", () => {
      const log = readFileSync(LOG, "utf8");
      expect(log).toContain("Uses a profile");
      expect(log).not.toMatch(/Theirs|Games/);
    });
  });
});
