/**
 * Starts the interface in the window.
 *
 * @packageDocumentation
 */
import { mount } from "svelte";
import App from "./App.svelte";
import { TauriBackend } from "./backend/tauri-backend";
import { logUncaughtErrors, startLogging } from "./log/logging";
import { ConnectedMonitors } from "./state/connected-monitors.svelte";
import { Descriptions } from "./state/descriptions.svelte";
import { Hotkeys } from "./state/hotkeys.svelte";
import { LiveChanges } from "./state/live-changes.svelte";
import { Mistakes } from "./state/mistakes.svelte";
import { OpenFile } from "./state/open-file.svelte";
import { Place } from "./state/place.svelte";
import { PreferenceState } from "./state/preferences.svelte";
import { AboutFile } from "./state/about-file.svelte";
import { Saving } from "./state/saving.svelte";
import "./styles/themes.css";
import "./styles/tokens.css";
import "./styles/base.css";

const backend = new TauriBackend();
await startLogging(backend);
const mistakes = new Mistakes();
logUncaughtErrors(window, () => {
  mistakes.notice();
});

const target = document.getElementById("app");
if (!target) throw new Error("The page has no element for the app.");

const openFile = new OpenFile(backend);
const descriptions = new Descriptions(backend);
const saving = new Saving(backend, openFile);
const preview = new AboutFile(openFile, () => backend.reviewSettings());
const hotkeys = new Hotkeys(backend.hotkeys);
const monitors = new ConnectedMonitors(backend);
const live = new LiveChanges(backend);
const preferences = new PreferenceState(backend);
// What the user doesn't want to see shouldn't flash up either
await preferences.load();
mount(App, {
  target,
  props: {
    backend,
    openFile,
    descriptions,
    saving,
    preview,
    hotkeys,
    monitors,
    live,
    preferences,
    mistakes,
    place: new Place(),
  },
});
// The first page shows the monitors, and shouldn't grow when they are known
await Promise.all([openFile.find(), descriptions.load(), monitors.look()]);
