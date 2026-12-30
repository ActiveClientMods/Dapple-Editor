import { describe, expect, test } from "bun:test";
import { planWorkspace, type WorkspacePlan } from "../../../src/settings/plan-workspace";
import type { JsonObject } from "../../../src/settings/values";
import { describeSetting, WHOLE } from "../support/settings";

/** Settings without any space around windows, so the numbers in the tests are easy to follow. */
const TIGHT: JsonObject = { border: false, default_workspace_padding: 0, default_container_padding: 0 };

/** What a test says about the settings file. */
interface Parts {
  /** The workspace. */
  readonly workspace?: JsonObject;
  /** The rest of its monitor. */
  readonly monitor?: JsonObject;
  /** The rest of the file. */
  readonly file?: JsonObject;
  /** How many windows there are. */
  readonly count?: number;
}

/**
 * Plans the only workspace of a monitor of 1000 by 800 pixels.
 *
 * @param parts - What the file says. Without it, there is no space around windows.
 * @returns The plan.
 */
function plan({ workspace = {}, monitor = {}, file = TIGHT, count = 1 }: Parts): WorkspacePlan {
  return planWorkspace({
    whole: { ...file, monitors: [{ ...monitor, workspaces: [workspace] }] },
    known: [],
    monitor: 0,
    workspace: 0,
    workArea: { left: 0, top: 0, width: 1000, height: 800 },
    count,
  });
}

/**
 * Finds the first window of the only workspace.
 *
 * @param parts - What the file says.
 * @returns Its place as left, top, width and height.
 */
function first(parts: Parts): number[] {
  const found = plan(parts);
  const window = found.kind === "drawn" ? found.windows[0] : undefined;
  return window ? [window.left, window.top, window.width, window.height] : [];
}

describe("Given a file that says nothing about space", () => {
  test("When a window is drawn, Then it has the paddings and the border of komorebi around it", () => {
    // 10 for the workspace, 10 for the window, 8 for the border, and the border lies 1 further in
    expect(first({ file: {} })).toEqual([27, 27, 946, 746]);
  });

  test("When the installed komorebi has another default, Then that one counts", () => {
    const known = [describeSetting("default_workspace_padding", WHOLE, { default: 100 })];
    const workArea = { left: 0, top: 0, width: 1000, height: 800 };
    const whole = { border: false, default_container_padding: 0 };
    expect(planWorkspace({ whole, known, monitor: 0, workspace: 0, workArea, count: 1 })).toEqual({
      kind: "drawn",
      layout: "BSP",
      windows: [{ left: 100, top: 100, width: 800, height: 600 }],
    });
  });
});

describe("Given a padding for everything, one for the monitor and one for the workspace", () => {
  const file = { ...TIGHT, default_workspace_padding: 1 };

  test("When a window is drawn, Then the closest one counts", () => {
    expect(first({ file })).toEqual([1, 1, 998, 798]);
    expect(first({ file, monitor: { workspace_padding: 2 } })).toEqual([2, 2, 996, 796]);
    expect(first({ file, monitor: { workspace_padding: 2 }, workspace: { workspace_padding: 0 } })).toEqual([
      0, 0, 1000, 800,
    ]);
  });
});

describe("Given an offset of the work area", () => {
  const offset = { left: 10, top: 20, right: 30, bottom: 40 };
  const small = { left: 1, top: 0, right: 1, bottom: 0 };

  test("When a window is drawn, Then right and bottom are taken from its size", () => {
    expect(first({ file: { ...TIGHT, global_work_area_offset: offset } })).toEqual([10, 20, 970, 760]);
  });

  test("When there are several, Then the closest one counts, and a rule before all", () => {
    const file = { ...TIGHT, global_work_area_offset: offset };
    expect(first({ file, monitor: { work_area_offset: small } })).toEqual([1, 0, 999, 800]);
    const workspace = { work_area_offset: offset, work_area_offset_rules: { "1": small, "2": offset } };
    expect(first({ workspace })).toEqual([1, 0, 999, 800]);
  });

  test("When there is one by number of windows, Then it is added up to its limit", () => {
    const monitor = { work_area_offset: small, window_based_work_area_offset: offset };
    expect(first({ monitor })).toEqual([11, 20, 969, 760]);
    expect(first({ monitor, workspace: { layout: "Rows" }, count: 2 })).toEqual([1, 0, 999, 400]);
    expect(first({ monitor: { ...monitor, window_based_work_area_offset_limit: 0 } })).toEqual([1, 0, 999, 800]);
    expect(first({ monitor, workspace: { apply_window_based_work_area_offset: false } })).toEqual([1, 0, 999, 800]);
  });
});

describe("Given rules by number of windows", () => {
  const workspace = { layout: "Columns", layout_rules: { "2": "Rows", "10": "Grid" } };

  test("When there are fewer windows, Then the layout of the workspace counts", () => {
    expect(plan({ workspace })).toMatchObject({ layout: "Columns" });
  });

  test("When there are more, Then the highest number that fits counts", () => {
    expect(plan({ workspace, count: 9 })).toMatchObject({ layout: "Rows" });
    expect(plan({ workspace, count: 10 })).toMatchObject({ layout: "Grid" });
  });
});

describe("Given options for a layout", () => {
  const wide = { column_ratios: [0.7] };
  const file = { ...TIGHT, layout_defaults: { Columns: { layout_options: { column_ratios: [0.2] } } } };

  test("When the workspace has none, Then the defaults for the layout count", () => {
    expect(first({ file, workspace: { layout: "Columns" }, count: 2 })).toEqual([0, 0, 200, 800]);
    expect(first({ file, workspace: { layout: "Rows" }, count: 2 })).toEqual([0, 0, 1000, 400]);
  });

  test("When the workspace has its own or a rule for them, Then the defaults don't count", () => {
    const own = { layout: "Columns", layout_options: wide };
    expect(first({ file, workspace: own, count: 2 })).toEqual([0, 0, 700, 800]);
    const rules = { layout: "Columns", layout_options_rules: { "3": wide } };
    expect(first({ file, workspace: rules, count: 2 })).toEqual([0, 0, 500, 800]);
    expect(first({ file, workspace: rules, count: 3 })).toEqual([0, 0, 700, 800]);
  });

  test("When there are gaps or values that break komorebi, Then the drawing goes on", () => {
    const gap = { layout: "Columns", layout_options: { column_ratios: [0.7, null, 0.1] } };
    expect(first({ workspace: gap, count: 2 })).toEqual([0, 0, 700, 800]);
    const none = { layout: "Grid", layout_options: { grid: { rows: 0 } } };
    expect(plan({ workspace: none, count: 4 })).toMatchObject({ kind: "drawn" });
  });

  test("When the layout is mirrored, Then the first window is on the other side", () => {
    const workspace = { layout: "Columns", layout_options: wide, layout_flip: "Horizontal" };
    expect(first({ workspace, count: 2 })).toEqual([300, 0, 700, 800]);
  });
});

describe("Given a workspace that can't be drawn", () => {
  test("When its layout is unknown, Then the plan names it", () => {
    expect(plan({ workspace: { layout: "Spiral" } })).toEqual({ kind: "unknown", layout: "Spiral" });
  });

  test("When it doesn't tile, Then the plan says so", () => {
    expect(plan({ workspace: { tile: false } })).toEqual({ kind: "loose" });
  });
});

describe("Given tabs above every window", () => {
  const file = { default_workspace_padding: 40, default_container_padding: 20, border_width: 8, border_offset: 0 };

  test("When a window is drawn, Then it is lower by the tabs and the space below them, as it was measured", () => {
    const plain = first({ file });
    expect(plain.slice(0, 2)).toEqual([68, 68]);
    const [left, top, width, height] = first({ file: { ...file, stackbar: { mode: "Always" } } });
    expect([left, top]).toEqual([68, 128]);
    expect([width, height]).toEqual([plain[2], (plain[3] ?? 0) - 60]);
    expect(first({ file: { ...file, stackbar: { mode: "OnStack" } } })).toEqual(plain);
  });
});
