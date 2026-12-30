import { describe, expect, test } from "bun:test";
import { LiveChanges } from "../../../src/state/live-changes.svelte";

describe("Given a komorebi that needs some time", () => {
  describe("When many changes come in the meantime", () => {
    test("Then only the newest ones are shown after the first", async () => {
      const waiting: (() => void)[] = [];
      let count = 0;
      const showChanges = (): Promise<void> => {
        count++;
        return new Promise((resolve) => waiting.push(resolve));
      };
      const live = new LiveChanges({ showChanges });

      const done = live.show();
      void live.show();
      void live.show();
      void live.show();
      expect(count).toBe(1);
      waiting.shift()?.();
      await Bun.sleep(0);
      expect(count).toBe(2);
      waiting.shift()?.();
      await done;

      expect(count).toBe(2);
    });
  });
});
