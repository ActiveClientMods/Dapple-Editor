import { describe, expect, test } from "bun:test";
import { describeFailure } from "../../../src/backend/describe-failure";

describe("Given a failure that the Rust part describes", () => {
  describe("When it is shown", () => {
    test("Then the user reads its sentence", () => {
      expect(describeFailure("The log can't be opened.")).toBe("The log can't be opened.");
    });
  });
});

describe("Given a mistake of the app", () => {
  describe("When it is shown", () => {
    test("Then the user reads what to do and not what the error says", () => {
      const text = describeFailure(new TypeError("undefined is not a function"));

      expect(text).toContain("open the log");
      expect(text).not.toContain("undefined");
    });
  });
});
