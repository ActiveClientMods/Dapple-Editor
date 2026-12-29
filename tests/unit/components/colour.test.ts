import { describe, expect, test } from "bun:test";
import { isHex, splitOpacity } from "../../../src/components/colour";

describe("Given a text for a colour", () => {
  describe("When it is checked", () => {
    test("Then only 3, 6 or 8 digits after # are a colour", () => {
      for (const text of ["#fff", "#5c8a64", "#5C8A6480"]) expect(isHex(text)).toBeTrue();
      for (const text of ["", "fff", "#ffff", "#ggg", "red", "#5c8a64 "]) expect(isHex(text)).toBeFalse();
    });
  });

  describe("When the picker needs six digits", () => {
    test("Then the opacity is apart, and a short colour is written out", () => {
      expect(splitOpacity("#5C8A6480")).toEqual({ colour: "#5c8a64", opacity: "80" });
      expect(splitOpacity("#5C8A64")).toEqual({ colour: "#5c8a64", opacity: "" });
      expect(splitOpacity("#aBc")).toEqual({ colour: "#aabbcc", opacity: "" });
      expect(splitOpacity("red")).toEqual({ colour: "#000000", opacity: "" });
    });
  });
});
