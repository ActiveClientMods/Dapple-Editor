import { readFileSync } from "node:fs";
import { $, expect } from "@wdio/globals";
import { SAMPLE, SETTINGS_FILE } from "../support/paths";

describe("Given the installed app", () => {
  describe("When it starts", () => {
    it("Then the window shows the settings file that komorebi uses", async () => {
      await expect($("h1")).toHaveText("Settings file");
      await expect($("footer")).toHaveText(expect.stringContaining(SETTINGS_FILE));
      await expect($("mark")).not.toBeExisting();
    });

    it("Then opening it changed nothing", () => {
      expect(readFileSync(SETTINGS_FILE).equals(readFileSync(SAMPLE))).toBe(true);
    });
  });
});
