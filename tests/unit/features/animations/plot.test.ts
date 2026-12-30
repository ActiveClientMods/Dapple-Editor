import { describe, expect, test } from "bun:test";
import { frameOf, limitPoint, toLeft, toPoint, toTop } from "../../../../src/features/animations/plot";

describe("Given the picture of a curve", () => {
  describe("When the curve or a handle leaves the usual range", () => {
    test("Then everything is in view", () => {
      expect(frameOf((time) => time)).toEqual({ lowest: -0.2, highest: 1.2 });
      const { lowest, highest } = frameOf((time) => time * 2, [0.5, -3, 0.5, 1]);
      expect(lowest).toBeLessThan(-3);
      expect(highest).toBeGreaterThan(2);
    });
  });

  describe("When a handle is dragged", () => {
    const frame = { lowest: -0.5, highest: 1.5 };

    test("Then it stays below the pointer", () => {
      const [left, top] = [toLeft(0.37), toTop(frame, 0.81)].map((place) => parseFloat(place) / 100);
      expect(toPoint(frame, left ?? NaN, top ?? NaN)).toEqual({ time: 0.37, value: 0.81 });
    });

    test("Then it stops at the start, the end and the edges of the picture", () => {
      expect(toPoint(frame, -1, -1)).toEqual({ time: 0, value: 1.5 });
      expect(limitPoint(frame, { time: 7, value: -7 })).toEqual({ time: 1, value: -0.5 });
    });
  });
});
