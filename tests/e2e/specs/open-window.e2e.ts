import { $, expect } from "@wdio/globals";

describe("Given the installed app", () => {
  describe("When it starts", () => {
    it("Then the window shows its name", async () => {
      await expect($("h1")).toHaveText("Dapple");
    });
  });
});
