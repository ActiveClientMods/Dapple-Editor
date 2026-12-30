import { describe, expect, test } from "bun:test";
import type { ArgumentInfo } from "../../../src/backend/generated/ArgumentInfo";
import {
  missingArgument,
  nameArgument,
  splitCommand,
  startCommand,
  writeCommand,
} from "../../../src/hotkeys/command-line";

/** Two arguments and one that can be left out. All are invented. */
const NEEDS: ArgumentInfo[] = [
  { name: "WAY", description: "", values: ["high", "far"], isOptional: false },
  { name: "PLACE", description: "", values: [], isOptional: false },
  { name: "COUNT", description: "", values: [], isOptional: true },
];

describe("Given a command as one line", () => {
  describe("When it is split and written again", () => {
    test.each([
      "jump high",
      "jump high here",
      "jump high here 3",
      'jump high "over there" 3',
      "jump high here --slow 5",
      "jump --slow 5",
      "jump high here 3 4",
      "jump",
    ])("Then %s is still the same", (text) => {
      expect(writeCommand(splitCommand(text, NEEDS))).toBe(text);
      expect(writeCommand(splitCommand(text, []))).toBe(text);
    });
  });

  describe("When it is split", () => {
    test("Then each argument has its value, and options stay together", () => {
      expect(splitCommand('jump far "over there" --slow 5', NEEDS)).toEqual({
        name: "jump",
        values: ["far", "over there", ""],
        others: "--slow 5",
      });
    });
  });
});

describe("Given what a command needs", () => {
  describe("When it is started", () => {
    test("Then it has the first allowed value, and the next argument is missing", () => {
      const text = startCommand("jump", NEEDS);
      expect(text).toBe("jump high");
      expect(missingArgument(splitCommand(text, NEEDS), NEEDS)?.name).toBe("PLACE");
    });
  });

  describe("When a value in the middle is missing", () => {
    test("Then the ones behind it don't move to its place", () => {
      expect(writeCommand({ name: "jump", values: ["high", "", "3"], others: "" })).toBe("jump high");
    });
  });

  describe("When only the optional one is missing", () => {
    test("Then nothing is missing", () => {
      expect(missingArgument(splitCommand("jump high here", NEEDS), NEEDS)).toBeUndefined();
    });
  });
});

describe("Given the name of an argument", () => {
  test("When it is shown, then it is written in words", () => {
    expect(nameArgument("OPERATION_DIRECTION")).toBe("Operation direction");
  });
});
