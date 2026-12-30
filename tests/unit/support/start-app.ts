import { render } from "@testing-library/svelte";
import App from "../../../src/App.svelte";
import { ConnectedMonitors } from "../../../src/state/connected-monitors.svelte";
import { Descriptions } from "../../../src/state/descriptions.svelte";
import { Hotkeys } from "../../../src/state/hotkeys.svelte";
import { LiveChanges } from "../../../src/state/live-changes.svelte";
import { OpenFile } from "../../../src/state/open-file.svelte";
import { Place } from "../../../src/state/place.svelte";
import { PreferenceState } from "../../../src/state/preferences.svelte";
import { AboutFile } from "../../../src/state/about-file.svelte";
import { Saving } from "../../../src/state/saving.svelte";
import type { FakeBackend } from "./fake-backend";

/**
 * Shows the whole window as it is after the start.
 *
 * @param backend - Stands in for the Rust part.
 * @returns A promise that is done when the file is open and described.
 */
export async function startApp(backend: FakeBackend): Promise<void> {
  const openFile = new OpenFile(backend);
  const descriptions = new Descriptions(backend);
  const saving = new Saving(backend, openFile);
  const preview = new AboutFile(openFile, () => backend.reviewSettings());
  const monitors = new ConnectedMonitors(backend);
  const preferences = new PreferenceState(backend);
  await preferences.load();
  render(App, {
    backend,
    openFile,
    descriptions,
    saving,
    preview,
    hotkeys: new Hotkeys(backend.hotkeys),
    monitors,
    live: new LiveChanges(backend),
    preferences,
    place: new Place(),
  });
  await Promise.all([openFile.find(), descriptions.load()]);
}
