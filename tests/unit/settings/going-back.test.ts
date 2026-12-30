import { describe, expect, test } from "bun:test";
import { canGoBack } from "../../../src/settings/going-back";
import { describeSetting, WHOLE } from "../support/settings";

describe("Given a setting at the top of the file", () => {
  const padding = describeSetting("padding", WHOLE, { default: 8 });

  describe("When the file has another value than the default", () => {
    test("Then it can go back", () => {
      expect(canGoBack(padding, ["padding"], 4, [padding])).toBeTrue();
    });
  });

  describe("When the file has the default, or nothing", () => {
    test("Then going back would change nothing", () => {
      expect(canGoBack(padding, ["padding"], 8, [padding])).toBeFalse();
      expect(canGoBack(padding, ["padding"], undefined, [padding])).toBeFalse();
    });
  });

  describe("When komorebi names no default", () => {
    test("Then every value can be taken out", () => {
      const plain = describeSetting("padding", WHOLE);
      expect(canGoBack(plain, ["padding"], 8, [plain])).toBeTrue();
    });
  });

  describe("When it is required", () => {
    test("Then it stays", () => {
      const required = describeSetting("padding", WHOLE, { default: 8, isRequired: true });
      expect(canGoBack(required, ["padding"], 4, [required])).toBeFalse();
    });
  });
});

describe("Given a setting of a monitor", () => {
  const padding = describeSetting("padding", WHOLE, { default: 8 });
  const path = ["monitors", 0, "padding"];

  describe("When it has the default, but follows a setting for all monitors", () => {
    test("Then it can go back, as the other one may differ", () => {
      expect(canGoBack(padding, path, 8, [padding])).toBeTrue();
    });
  });

  describe("When it has the default and follows nothing", () => {
    test("Then going back would change nothing", () => {
      expect(canGoBack(padding, path, 8, [])).toBeFalse();
    });
  });
});
