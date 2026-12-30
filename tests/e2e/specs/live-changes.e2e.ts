import { existsSync, readFileSync, rmSync } from "node:fs";
import { $, browser, expect } from "@wdio/globals";
import { writeBorderWidth } from "../support/fields";
import { SAMPLE, SENT_COMMANDS, SETTINGS_FILE } from "../support/paths";

/**
 * Waits until komorebi got a command, and nothing else.
 *
 * @param command - The command.
 */
async function expectSent(command: string): Promise<void> {
  const read = (): string => (existsSync(SENT_COMMANDS) ? readFileSync(SENT_COMMANDS, "utf8").trim() : "");
  await browser.waitUntil(() => read() !== "", { timeoutMsg: "komorebi got no command." });
  expect(read()).toBe(command);
  rmSync(SENT_COMMANDS);
}

describe("Given a running komorebi", () => {
  before(() => {
    rmSync(SENT_COMMANDS, { force: true });
  });

  describe("When the width of the border is changed and undone", () => {
    it("Then komorebi shows both at once, and the file is as before", async () => {
      await writeBorderWidth(7);
      await expectSent("border-width -- 7");
      await $("aria/Undo (Ctrl+Z)").click();
      await expectSent("border-width -- 4");
      expect(readFileSync(SETTINGS_FILE).equals(readFileSync(SAMPLE))).toBe(true);
    });
  });
});
