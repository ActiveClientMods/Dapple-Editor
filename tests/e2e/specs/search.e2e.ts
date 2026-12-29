import { $, browser, expect } from "@wdio/globals";
import { Key } from "webdriverio";

describe("Given the settings that the app has opened", () => {
  describe("When a setting of a workspace is looked for with the keyboard", () => {
    it("Then the focus is in its field", async () => {
      await expect($("button=Settings file")).toBeDisplayed();
      await browser.keys([Key.Ctrl, "f"]);
      await expect($("aria/Search settings")).toBeFocused();
      await browser.keys("container padding workspaces");
      await expect($("main [role=status]")).toHaveText("1 setting fits.");
      await browser.keys("Enter");

      await expect($("h1")).toHaveText("Monitors");
      const row = await browser.execute(() => document.activeElement?.closest("[id^=setting]")?.id ?? "");
      expect(decodeURIComponent(row)).toBe('setting-["monitors",0,"workspaces",0,"container_padding"]');
    });
  });
});
