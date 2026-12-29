import { readFileSync, writeFileSync } from "node:fs";
import { $, expect } from "@wdio/globals";
import { SAMPLE, SETTINGS_FILE } from "../support/paths";

describe("Given a settings file with a mistake", () => {
  describe("When it is read", () => {
    it("Then the window shows the line, and the file is as before", async () => {
      const broken = '{\r\n\t"border": true\r\n\t"border_width": 4\r\n}\r\n';
      await $("nav").$("button=Settings file").click();
      writeFileSync(SETTINGS_FILE, broken);

      await $("button=Read again").click();

      await expect($("h1")).toHaveText("The settings file has a mistake");
      await expect($("mark")).toHaveText(expect.stringContaining('"border": true'));
      expect(readFileSync(SETTINGS_FILE, "utf8")).toBe(broken);
    });
  });

  describe("When it is corrected and read again", () => {
    it("Then the mistake is gone", async () => {
      writeFileSync(SETTINGS_FILE, readFileSync(SAMPLE));

      await $("button=Read again").click();

      await expect($("h1")).toHaveText("Settings file");
      await expect($("[role=alert]")).not.toBeExisting();
    });
  });
});
