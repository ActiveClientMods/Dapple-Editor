import { describe, expect, test } from "bun:test";
import type { JsonValue } from "../../../src/backend/generated/serde_json/JsonValue";
import { readAnimation } from "../../../src/settings/animation";

describe("Given a file without animations", () => {
  describe("When they are read", () => {
    test("Then they are off and have the measured defaults", () => {
      const animation = readAnimation({}, "movement");
      expect(animation).toMatchObject({ isOn: false, duration: 250, rate: 60 });
      expect(animation.curve?.(0.3)).toBe(0.3);
    });
  });
});

describe("Given one value for all animations", () => {
  describe("When a kind is read", () => {
    test("Then it has this value", () => {
      const whole = { animation: { enabled: true, duration: 400, fps: 30, style: [0, 1, 0, 1] } };
      for (const animated of ["movement", "transparency"] as const) {
        const animation = readAnimation(whole, animated);
        expect(animation).toMatchObject({ isOn: true, duration: 400, rate: 30, handles: [0, 1, 0, 1] });
      }
    });
  });
});

describe("Given values for only one kind of animation", () => {
  const whole = {
    animation: { enabled: { movement: true }, duration: { movement: 90 }, style: { movement: "EaseInQuad" } },
  };

  describe("When it is read", () => {
    test("Then it has them, and the other kind has the defaults", () => {
      expect(readAnimation(whole, "movement")).toMatchObject({ isOn: true, duration: 90 });
      expect(readAnimation(whole, "movement").curve?.(0.5)).toBe(0.25);
      expect(readAnimation(whole, "transparency")).toMatchObject({ isOn: false, duration: 250 });
      expect(readAnimation(whole, "transparency").curve?.(0.5)).toBe(0.5);
    });
  });
});

describe("Given a style", () => {
  describe("When the way to it is needed", () => {
    test("Then it leads to where the file has it", () => {
      const wayTo = (style: JsonValue) => readAnimation({ animation: { style } }, "movement").stylePath;
      expect(wayTo([0, 0, 1, 1])).toEqual(["animation", "style"]);
      expect(wayTo({ transparency: "Linear" })).toEqual(["animation", "style", "movement"]);
    });
  });
});

describe("Given values that no animation can have", () => {
  describe("When they are read", () => {
    test("Then the preview can still play", () => {
      const whole = { animation: { enabled: "yes", duration: -5, fps: 0, style: "Unknown" } };
      expect(readAnimation(whole, "movement")).toMatchObject({ isOn: false, duration: 0, rate: 1, curve: undefined });
    });
  });
});
