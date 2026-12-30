import { describe, expect, test } from "bun:test";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import type { Kind } from "../../../../src/backend/generated/Kind";
import Workspaces from "../../../../src/features/workspaces/Workspaces.svelte";
import type { JsonValue } from "../../../../src/backend/generated/serde_json/JsonValue";
import { Editor } from "../../../../src/state/editor.svelte";
import { OpenFile } from "../../../../src/state/open-file.svelte";
import { contextsFor } from "../../support/contexts";
import { FakeBackend } from "../../support/fake-backend";
import { describeSetting, LAYOUT, SHARE, WHOLE } from "../../support/settings";

/** What a workspace can have. */
const WORKSPACE: Extract<Kind, { kind: "group" }> = {
  kind: "group",
  refusesOthers: false,
  settings: [
    describeSetting("layout", LAYOUT, { default: "BSP" }),
    describeSetting("layout_flip", { kind: "text" }),
    describeSetting("layout_options", {
      kind: "group",
      refusesOthers: false,
      settings: [
        describeSetting("column_ratios", { kind: "list", item: SHARE, fewest: null, most: 5 }),
        describeSetting("scrolling", WHOLE),
      ],
    }),
    describeSetting("name", { kind: "text" }, { isRequired: true }),
  ],
};

/**
 * Shows the workspaces of the first monitor.
 *
 * @param workspaces - What the file has.
 * @returns Holds the settings.
 */
async function show(workspaces: JsonValue[]): Promise<FakeBackend> {
  const backend = new FakeBackend({ monitors: [{ workspaces }] });
  const openFile = new OpenFile(backend);
  await openFile.find();
  const area = { left: 0, top: 0, width: 1600, height: 900 };
  const editor = new Editor(openFile, []);
  const props = { editor, index: 0, monitor: { area, workArea: area }, kind: WORKSPACE };
  render(Workspaces, { props, context: contextsFor(backend) });
  return backend;
}

/**
 * Counts the windows in the large preview.
 *
 * @returns How many there are.
 */
function windowsInPreview(): number {
  return screen.getByRole("group", { name: "Preview" }).querySelectorAll(".window").length;
}

describe("Given two workspaces", () => {
  const workspaces = [
    { name: "write", layout: "BSP" },
    { name: "read", layout: "Rows" },
  ];

  test("When they are shown, Then the first one is chosen with its layout", async () => {
    await show(workspaces);
    expect(screen.getByRole("button", { name: "write" }).getAttribute("aria-pressed")).toBe("true");
    expect(screen.getByRole<HTMLInputElement>("radio", { name: "BSP" }).checked).toBe(true);
    expect(screen.queryByRole("radio", { name: "Hidden" })).toBeNull();
  });

  test("When another layout is clicked, Then only the layout of this workspace changes", async () => {
    const backend = await show(workspaces);
    await fireEvent.click(screen.getByRole("radio", { name: "Rows" }));
    await waitFor(() => {
      expect(backend.current["monitors"]).toEqual([
        {
          workspaces: [
            { name: "write", layout: "Rows" },
            { name: "read", layout: "Rows" },
          ],
        },
      ]);
    });
  });

  test("When the slider moves, Then the preview has as many windows", async () => {
    await show(workspaces);
    expect(windowsInPreview()).toBe(3);
    await fireEvent.input(screen.getByRole("slider", { name: "3 windows" }), { target: { value: "5" } });
    expect(windowsInPreview()).toBe(5);
    expect(screen.getByRole("slider", { name: "5 windows" })).toBeTruthy();
  });

  test("When one is added, Then it has its number as a name and is chosen", async () => {
    const backend = await show(workspaces);
    await fireEvent.click(screen.getByRole("button", { name: "Add workspace" }));
    const added = await screen.findByRole("button", { name: /3/ });
    expect(added.getAttribute("aria-pressed")).toBe("true");
    expect(screen.getByRole<HTMLInputElement>("radio", { name: "BSP" }).checked).toBe(true);
    expect(backend.current["monitors"]).toEqual([{ workspaces: [...workspaces, { name: "3" }] }]);
  });

  test("When the last one is removed, Then the one before it is chosen", async () => {
    await show(workspaces);
    await fireEvent.click(screen.getByRole("button", { name: "read" }));
    await fireEvent.click(screen.getByRole("button", { name: "Remove this workspace" }));
    await waitFor(() => {
      expect(screen.queryByRole("button", { name: "read" })).toBeNull();
    });
    expect(screen.getByRole("button", { name: /write/ }).getAttribute("aria-pressed")).toBe("true");
  });
});

describe("Given a workspace with columns that share the space", () => {
  // What is around the workspace in the file
  const file = (workspace: JsonValue) => [{ workspaces: [workspace] }];

  test("When it is mirrored and back again, Then nothing is left in the file", async () => {
    const backend = await show([{ name: "a" }]);
    await fireEvent.click(screen.getByRole("radio", { name: "Left and right" }));
    await waitFor(() => {
      expect(backend.current["monitors"]).toEqual(file({ name: "a", layout_flip: "Horizontal" }));
    });
    await fireEvent.click(screen.getByRole("radio", { name: "Not mirrored" }));
    await waitFor(() => {
      expect(backend.current["monitors"]).toEqual(file({ name: "a" }));
    });
  });

  test("When the options are opened, Then only those that count for the layout are there", async () => {
    await show([{ name: "a", layout_options: { column_ratios: [0.3] } }]);
    await fireEvent.click(screen.getByRole("button", { name: /^Layout options/ }));
    expect(screen.getByRole("button", { name: /^Column ratios/ })).toBeTruthy();
    expect(screen.queryByText("scrolling")).toBeNull();
  });

  test("When the slider of a share is let go, Then the file has the new share", async () => {
    const backend = await show([{ name: "a", layout_options: { column_ratios: [0.3] } }]);
    await fireEvent.click(screen.getByRole("button", { name: /^Layout options/ }));
    await fireEvent.click(screen.getByRole("button", { name: /^Column ratios/ }));
    const slider = screen.getByRole<HTMLInputElement>("slider", { name: /Column ratios/ });

    await fireEvent.input(slider, { target: { value: "0.7" } });
    expect(screen.getByRole<HTMLInputElement>("spinbutton", { name: /Column ratios/ }).value).toBe("0.7");
    expect(backend.current["monitors"]).toEqual(file({ name: "a", layout_options: { column_ratios: [0.3] } }));

    await fireEvent.change(slider);
    await waitFor(() => {
      expect(backend.current["monitors"]).toEqual(file({ name: "a", layout_options: { column_ratios: [0.7] } }));
    });
  });
});

describe("Given a workspace that Dapple can't draw as it is", () => {
  test("When its layout is unknown, Then the preview says so", async () => {
    await show([{ name: "new", layout: "HexSpiral" }]);
    expect(screen.getByText("Dapple can't draw the layout Hex Spiral.")).toBeTruthy();
    expect(windowsInPreview()).toBe(0);
  });

  test("When a rule changes the layout, Then the preview says from where it comes", async () => {
    await show([{ name: "many", layout_rules: { "3": "Rows" } }]);
    expect(screen.getByText("With 3 windows, a rule changes the layout to Rows.")).toBeTruthy();
  });
});
