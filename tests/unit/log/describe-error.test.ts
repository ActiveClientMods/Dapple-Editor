import { describe, expect, test } from "bun:test";
import { describeError } from "../../../src/log/describe-error";

describe("Given an error whose message quotes the settings", () => {
  describe("When it is described for the log", () => {
    test("Then only its name and the places in the code are left", () => {
      const error = new TypeError("secret-title.exe\n    at a second line");

      const text = describeError(error);

      expect(text).toStartWith("TypeError at ");
      expect(text).toContain("describe-error.test.ts");
      expect(text).not.toContain("secret-title");
      expect(text).not.toContain("second line");
    });
  });
});

describe("Given something thrown that is no error", () => {
  describe("When it is described for the log", () => {
    test("Then only its type is left", () => {
      expect(describeError("secret-title.exe")).toBe("string");
    });
  });
});
