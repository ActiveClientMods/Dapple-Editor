import { readFileSync } from "node:fs";
import { $, browser, expect } from "@wdio/globals";
import { expectReview } from "../support/fields";
import { SAMPLE, SETTINGS_FILE } from "../support/paths";

/** The style in the invented settings. */
const STYLE = '"EaseOutCubic"';

describe("Given the settings that the app has opened", () => {
  const original = readFileSync(SAMPLE, "utf8");

  describe("When the style becomes an own curve and one of its handles is dragged", () => {
    it("Then the file has the new curve, and nothing else differs", async () => {
      await $("nav").$("button*=Animations").click();
      // The driver can't choose in native menus
      await browser.execute(() => {
        const kind = [...document.querySelectorAll("select")].find((one) => one.textContent.includes("Own curve"));
        if (!kind) throw new Error("There is no choice between named and own curves.");
        kind.selectedIndex = 1;
        kind.dispatchEvent(new Event("change", { bubbles: true }));
      });
      const handle = $("button[aria-label^='Second handle']");
      await expect(handle).toHaveAttribute("aria-label", "Second handle, time 0.7, value 1");
      await handle.dragAndDrop({ x: -60, y: 40 });
      await expect(handle).not.toHaveAttribute("aria-label", "Second handle, time 0.7, value 1");
      await expectReview("Review 1 change");
      const text = await handle.getAttribute("aria-label");
      const [, time, value] = /time ([\d.]+), value ([\d.]+)/.exec(text ?? "") ?? [];
      // How far it goes depends on the size of the picture, and so on the screen
      expect(Number(time)).toBeLessThan(0.7);
      expect(Number(value)).toBeLessThan(1);

      await $("button=Save").click();
      await expect($("footer")).toHaveText(expect.stringContaining("Saved."));
      const curve = `[0.34, 1.03, ${time}, ${value}]`;
      expect(readFileSync(SETTINGS_FILE, "utf8")).toBe(original.replace(STYLE, curve));
    });
  });

  describe("When the preview is played", () => {
    it("Then it ends by itself", async () => {
      await $("button=Play").click();
      await expect($("button=Stop")).toBeDisplayed();
      await expect($("button=Play")).toBeDisplayed();
    });
  });
});
