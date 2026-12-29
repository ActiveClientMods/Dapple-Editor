import { beforeEach, describe, expect, test } from "bun:test";
import { getLogger } from "@logtape/logtape";
import type { WindowEntry } from "../../../src/backend/generated/WindowEntry";
import { logUncaughtErrors, startLogging } from "../../../src/log/logging";

describe("Given a window that logs", () => {
  let entries: WindowEntry[];

  beforeEach(async () => {
    entries = [];
    await startLogging({
      writeLog: (entry) => {
        entries.push(entry);
        return Promise.resolve();
      },
    });
  });

  describe("When something is logged", () => {
    test("Then the log file gets it with its values", () => {
      getLogger(["window", "rules"]).info("Shows {count} rules", { count: 3 });

      expect(entries).toEqual([{ level: "info", category: "window.rules", message: "Shows 3 rules" }]);
    });
  });

  describe("When an error is not handled", () => {
    test("Then the log file gets it without its message", () => {
      const target = new EventTarget();
      logUncaughtErrors(target as Window);

      target.dispatchEvent(Object.assign(new Event("error"), { error: new RangeError("secret-title.exe") }));
      target.dispatchEvent(Object.assign(new Event("unhandledrejection"), { reason: "secret-title.exe" }));

      expect(entries.map(({ level }) => level)).toEqual(["error", "error"]);
      expect(entries[0]?.message).toContain("RangeError at ");
      expect(entries[1]?.message).toContain("Unhandled rejection");
      expect(JSON.stringify(entries)).not.toContain("secret-title");
    });
  });
});
