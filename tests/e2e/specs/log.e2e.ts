import { readFileSync } from "node:fs";
import { $, browser, expect } from "@wdio/globals";
import { LOG } from "../support/paths";

describe("Given the open app", () => {
  describe("When something in the window fails", () => {
    it("Then the log has the start of the app and the place of the mistake, but not its message", async () => {
      await expect($("h1")).toBeDisplayed();
      await browser.execute(() => {
        setTimeout(() => {
          throw new RangeError("secret-title.exe");
        });
      });

      await browser.waitUntil(() => readFileSync(LOG, "utf8").includes("RangeError"));
      const log = readFileSync(LOG, "utf8");
      expect(log).toContain("Dapple started");
      expect(log).toContain("window.errors");
      expect(log).not.toContain("secret-title");
    });
  });
});
