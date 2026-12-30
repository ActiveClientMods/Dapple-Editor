import { describe, expect, test } from "bun:test";
import { takeSteps } from "../../../src/components/number-steps";

const FREE = { smallest: null, largest: null };

describe("Given a number and the size of a step", () => {
  describe("When steps are taken", () => {
    test.each([
      [0.31, 0.01, 1, 0.32],
      [0.31, 0.01, -1, 0.3],
      [0.1, 0.01, 10, 0.2],
      [0.07, 0.01, 1, 0.08],
      [-0.01, 0.01, 1, 0],
      [180, 10, 1, 190],
      [4, 1, -5, -1],
    ])("Then %p with steps of %p becomes, after %p of them, %p", (value, step, count, next) => {
      expect(takeSteps(value, step, count, FREE)).toBe(next);
    });
  });

  describe("When the number lies between two steps", () => {
    test("Then the next step is the closest one in that direction", () => {
      expect(takeSteps(0.315, 0.01, 1, FREE)).toBe(0.32);
      expect(takeSteps(0.315, 0.01, -1, FREE)).toBe(0.31);
      expect(takeSteps(183, 10, 1, FREE)).toBe(190);
      expect(takeSteps(183, 10, -1, FREE)).toBe(180);
    });
  });

  describe("When there is a limit", () => {
    test("Then the steps end there", () => {
      expect(takeSteps(0.95, 0.01, 10, { smallest: 0, largest: 1 })).toBe(1);
      expect(takeSteps(0.05, 0.01, -10, { smallest: 0, largest: 1 })).toBe(0);
    });
  });
});
