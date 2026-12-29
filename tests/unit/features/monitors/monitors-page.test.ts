import { describe, expect, test } from "bun:test";
import { render, screen, waitFor } from "@testing-library/svelte";
import type { Kind } from "../../../../src/backend/generated/Kind";
import type { Setting } from "../../../../src/backend/generated/Setting";
import MonitorsPage from "../../../../src/features/monitors/MonitorsPage.svelte";
import type { JsonObject, SettingsPath } from "../../../../src/settings/values";
import { ConnectedMonitors } from "../../../../src/state/connected-monitors.svelte";
import { Editor } from "../../../../src/state/editor.svelte";
import { OpenFile } from "../../../../src/state/open-file.svelte";
import { FakeBackend } from "../../support/fake-backend";
import { inventMonitor } from "../../support/monitors";
import { describeSetting, WHOLE } from "../../support/settings";

/** The settings of one monitor. */
const MONITOR: Kind = {
  kind: "group",
  refusesOthers: false,
  settings: [
    describeSetting("workspace_padding", WHOLE),
    describeSetting(
      "workspaces",
      { kind: "list", item: { kind: "text" }, fewest: null, most: null },
      { isRequired: true },
    ),
  ],
};

/** The settings of the page. */
const SETTINGS: readonly Setting[] = [
  describeSetting("monitors", { kind: "list", item: MONITOR, fewest: null, most: null }),
  describeSetting("default_workspace_padding", WHOLE),
];

/** What a test needs to know to show the page. */
interface Start {
  /** What is in the file. */
  readonly saved?: JsonObject;
  /** Whether komorebi runs. */
  readonly isCertain?: boolean;
  /** The settings that komorebi knows. */
  readonly settings?: readonly Setting[];
  /** Where the page should lead. */
  readonly target?: SettingsPath;
}

/**
 * Shows the page with two connected monitors, A and B.
 *
 * @param start - What is different from an empty file and a running komorebi.
 * @returns What is behind the page.
 */
async function show({ saved = {}, isCertain = true, settings = SETTINGS, target = [] }: Start): Promise<FakeBackend> {
  const backend = new FakeBackend(saved, settings);
  backend.desktop = { monitors: [inventMonitor("A"), inventMonitor("B", 1600)], isCertain };
  const openFile = new OpenFile(backend);
  await openFile.find();
  const monitors = new ConnectedMonitors(backend);
  await monitors.look();
  const editor = new Editor(openFile, settings);
  // `target` is also a name that `render` knows, so the properties need their own object
  render(MonitorsPage, { props: { title: "Monitors", summary: "About them.", editor, monitors, settings, target } });
  return backend;
}

/**
 * Finds the button of a monitor.
 *
 * @param number - Its number, as the user reads it.
 * @returns The button.
 */
function monitorButton(number: number): HTMLElement {
  return screen.getByRole("button", { name: new RegExp(`Monitor ${number}`) });
}

/**
 * Tells which monitor is chosen.
 *
 * @returns The heading above its settings.
 */
function chosen(): string | null {
  return screen.getAllByRole("heading", { level: 2 })[0]?.textContent ?? null;
}

describe("Given settings for three monitors, of which two are connected", () => {
  const saved = { monitors: [1, 2, 3].map((number) => ({ workspace_padding: number, workspaces: [] })) };

  test("When the page opens, Then it shows the first monitor with its settings", async () => {
    await show({ saved });
    expect(chosen()).toBe("Monitor 1");
    expect(monitorButton(1).getAttribute("aria-pressed")).toBe("true");
    expect(screen.getByRole<HTMLInputElement>("spinbutton", { name: "Workspace padding" }).value).toBe("1");
  });

  test("When another monitor is chosen, Then its settings appear", async () => {
    await show({ saved });
    monitorButton(2).click();
    await waitFor(() => {
      expect(screen.getByRole<HTMLInputElement>("spinbutton", { name: "Workspace padding" }).value).toBe("2");
    });
  });

  test("When the third one is chosen, Then the page says that nobody uses its settings", async () => {
    await show({ saved });
    monitorButton(3).click();
    await screen.findByText("No connected monitor uses these settings.");
  });

  test("When the page leads to a setting of the second one, Then this one is chosen", async () => {
    await show({ saved, target: ["monitors", 1, "workspace_padding"] });
    expect(chosen()).toBe("Monitor 2");
  });

  test("When the last one is removed while it is chosen, Then the first one is shown", async () => {
    const backend = await show({ saved, target: ["monitors", 2] });
    screen.getByRole("button", { name: "Remove these settings of monitor 3" }).click();
    await waitFor(() => {
      expect(chosen()).toBe("Monitor 1");
    });
    expect(backend.current["monitors"]).toHaveLength(2);
  });
});

describe("Given a file without monitors", () => {
  test("When settings are added for the second monitor, Then the first one gets an entry too", async () => {
    const backend = await show({});
    monitorButton(2).click();
    await screen.findByRole("heading", { name: "Monitor 2" });
    screen.getByRole("button", { name: "Add settings" }).click();
    await waitFor(() => {
      expect(backend.current).toEqual({ monitors: [{ workspaces: [] }, { workspaces: [] }] });
    });
    expect(chosen()).toBe("Monitor 2");
  });
});

describe("Given a komorebi that doesn't run", () => {
  test("When the page opens, Then it says that it guesses", async () => {
    await show({ isCertain: false });
    expect(screen.getByText(/komorebi isn't running/)).toBeDefined();
  });
});

describe("Given a komorebi that describes monitors in another way", () => {
  test("When the page opens, Then all settings are plain lines", async () => {
    await show({ settings: [describeSetting("monitors", { kind: "other" })] });
    expect(screen.queryByRole("list", { name: "Connected monitors" })).toBeNull();
    expect(screen.getByText("Monitors", { selector: "span" })).toBeDefined();
  });
});
