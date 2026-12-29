import { describe, expect, test } from "bun:test";
import type { JsonValue } from "../../../src/backend/generated/serde_json/JsonValue";
import { placeMonitors } from "../../../src/settings/monitors";
import { inventMonitor } from "../support/monitors";

/**
 * Finds the positions for two monitors that are called A and B.
 *
 * @param preferences - Which positions are kept for which monitor.
 * @param isCertain - Whether komorebi named the monitors.
 * @returns The positions for A and B.
 */
function positions(preferences?: JsonValue, isCertain = true): number[] {
  const monitors = [inventMonitor("A"), inventMonitor("B", 1600)];
  return placeMonitors({ monitors, isCertain }, preferences).map(({ index }) => index);
}

describe("Given two connected monitors", () => {
  test("When the file has no preferences, Then they use the settings in their order", () => {
    expect(positions()).toEqual([0, 1]);
  });

  test("When a position is kept for one of them, Then the other one takes the first free position", () => {
    expect(positions({ "0": "B-id" })).toEqual([1, 0]);
    expect(positions({ "2": "A-id" })).toEqual([2, 0]);
  });

  test("When a position is kept for a monitor that isn't connected, Then nobody uses it", () => {
    expect(positions({ "0": "C-id" })).toEqual([1, 2]);
    expect(positions({ "1": "C-id" })).toEqual([0, 2]);
  });

  test("When a preference has only the name of the model, Then it doesn't fit", () => {
    expect(positions({ "1": "A" })).toEqual([0, 2]);
  });

  test("When komorebi doesn't run, Then their order is the best guess", () => {
    expect(positions({ "0": "B-id" }, false)).toEqual([0, 1]);
  });

  test("When the preferences are no names, Then they don't count", () => {
    expect(positions(["A-id"])).toEqual([0, 1]);
  });
});
