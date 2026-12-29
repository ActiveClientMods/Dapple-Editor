import { render } from "@testing-library/svelte";
import type { Setting } from "../../../src/backend/generated/Setting";
import { WINDOWS } from "../../../src/features/rules/windows";
import SettingsPage from "../../../src/features/settings/SettingsPage.svelte";
import type { JsonObject } from "../../../src/settings/values";
import { Editor } from "../../../src/state/editor.svelte";
import { OpenWindows } from "../../../src/state/open-windows.svelte";
import { OpenFile } from "../../../src/state/open-file.svelte";
import { FakeBackend } from "./fake-backend";

/** A page that is shown, and what is behind it. */
export interface ShownPage {
  /** Holds the settings. */
  readonly backend: FakeBackend;
  /** The state of the file. */
  readonly openFile: OpenFile;
}

/**
 * Shows a page with settings.
 *
 * @param settings - The settings of the page.
 * @param saved - What is in the file.
 * @returns What is behind the page.
 */
export async function showPage(settings: readonly Setting[], saved: JsonObject = {}): Promise<ShownPage> {
  const backend = new FakeBackend(saved, settings);
  const openFile = new OpenFile(backend);
  await openFile.find();
  const props = { title: "Page", summary: "About it.", editor: new Editor(openFile, settings), settings };
  render(SettingsPage, { props, context: new Map([[WINDOWS, new OpenWindows(backend)]]) });
  return { backend, openFile };
}
