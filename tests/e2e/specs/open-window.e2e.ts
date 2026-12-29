import { readFileSync } from "node:fs";
import { $, expect } from "@wdio/globals";
import { SAMPLE, SETTINGS_FILE } from "../support/paths";

describe("Given the installed app", () => {
  describe("When it starts", () => {
    it("Then the window shows the settings that komorebi describes, and which file it is", async () => {
      await expect($("h1")).toHaveText("Monitors");
      await expect($("code=default_workspace_padding")).toBeDisplayed();
      await expect($("footer")).toHaveText(expect.stringContaining(SETTINGS_FILE));
    });

    it("Then opening it changed nothing", () => {
      expect(readFileSync(SETTINGS_FILE).equals(readFileSync(SAMPLE))).toBe(true);
    });
  });
});
