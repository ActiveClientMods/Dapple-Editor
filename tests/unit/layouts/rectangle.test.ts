import { describe, expect, test } from "bun:test";
import { surround } from "../../../src/layouts/rectangle";

describe("Given rectangles on both sides of the origin", () => {
  test("When they are surrounded, Then the result reaches from the first edge to the last", () => {
    const rectangles = [
      { left: 0, top: 0, width: 100, height: 50 },
      { left: -30, top: 20, width: 30, height: 60 },
    ];
    expect(surround(rectangles)).toEqual({ left: -30, top: 0, width: 130, height: 80 });
  });
});
