import { readFileSync } from "node:fs";
import { $, expect } from "@wdio/globals";
import { SAMPLE } from "../support/paths";

describe("Given a settings file with a name that komorebi doesn't know", () => {
  describe("When its page is opened", () => {
    it("Then the name is listed with its line, and the line is marked", async () => {
      const name = "a_setting_that_nobody_knows";
      const lines = readFileSync(SAMPLE, "utf8").split("\n");
      const number = lines.findIndex((line) => line.includes(name)) + 1;

      await $("nav").$("button=Settings file").click();

      await expect($(`//ul[@aria-label='Findings']//button[.//code='${name}']`)).toHaveText(
        expect.stringContaining(`Line ${number}`),
      );
      await expect($(`[data-line="${number}"] mark`)).toHaveText(expect.stringContaining(name));
    });
  });
});
