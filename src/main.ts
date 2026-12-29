/**
 * Starts the interface in the window.
 *
 * @packageDocumentation
 */
import { mount } from "svelte";
import App from "./App.svelte";
import { TauriBackend } from "./backend/tauri-backend";
import { logUncaughtErrors, startLogging } from "./log/logging";
import { Descriptions } from "./state/descriptions.svelte";
import { OpenFile } from "./state/open-file.svelte";
import "./styles/tokens.css";
import "./styles/base.css";

const backend = new TauriBackend();
await startLogging(backend);
logUncaughtErrors(window);

const target = document.getElementById("app");
if (!target) throw new Error("The page has no element for the app.");

const openFile = new OpenFile(backend);
const descriptions = new Descriptions(backend);
mount(App, { target, props: { backend, openFile, descriptions } });
await Promise.all([openFile.find(), descriptions.load()]);
