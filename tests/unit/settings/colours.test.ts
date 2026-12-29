import { describe, expect, test } from "bun:test";
import { toHex } from "../../../src/settings/colours";

describe("Given a colour from the settings file", () => {
  describe("When it is written as a text", () => {
    test("Then three numbers become digits, and everything else stays readable", () => {
      expect(toHex("#5C8a64")).toBe("#5C8a64");
      expect(toHex({ r: 92, g: 138, b: 0 })).toBe("#5c8a00");
      expect(toHex({ r: 92 })).toBe('{"r":92}');
      expect(toHex(7)).toBe("7");
    });
  });
});
