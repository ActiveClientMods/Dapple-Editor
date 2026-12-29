import { describe, expect, test } from "bun:test";
import { FLIPS, toFlip } from "../../../src/layouts/flip";
import { sketch } from "../../../src/layouts/sketch";

const AREA = { left: 0, top: 0, width: 200, height: 100 };

describe("Given a layout for a small picture", () => {
  test("When it is drawn, Then the gaps are part of the picture", () => {
    expect(sketch("Columns", AREA, 2)).toEqual([
      { left: 4, top: 4, width: 94, height: 92 },
      { left: 102, top: 4, width: 94, height: 92 },
    ]);
  });

  test("When it is mirrored, Then the first window is on the other side", () => {
    expect(sketch("Columns", AREA, 2, "Horizontal")[0]?.left).toBe(102);
  });

  test("When nobody knows it, Then there are no windows", () => {
    expect(sketch("Spiral", AREA, 2)).toEqual([]);
  });
});

describe("Given a value for the way to mirror", () => {
  test("When it is read, Then only the known ways count", () => {
    expect(FLIPS.map(toFlip)).toEqual([...FLIPS]);
    expect(toFlip("Diagonal")).toBeUndefined();
    expect(toFlip(undefined)).toBeUndefined();
  });
});
