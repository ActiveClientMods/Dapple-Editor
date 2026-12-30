import { describe, expect, test } from "bun:test";
import { findCommands } from "../../../src/hotkeys/find-commands";

/** Invented commands. */
const COMMANDS = [
  { name: "cycle-focus", description: "Go on" },
  { name: "focus", description: "Go somewhere" },
  { name: "close", description: "End the window with the focus" },
];

describe("Given the commands of komorebi", () => {
  test.each([
    ["", ["cycle-focus", "focus", "close"]],
    ["focus", ["focus", "cycle-focus", "close"]],
    ["Focus cycle", ["cycle-focus"]],
    ["window end", ["close"]],
    ["fly", []],
  ])("When somebody writes %p, then the best ones come first", (query, expected) => {
    expect(findCommands(COMMANDS, query).map(({ name }) => name)).toEqual(expected);
  });
});
