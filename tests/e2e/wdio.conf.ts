/**
 * Runs the end-to-end tests against the real app, which `bun run build:e2e` builds with the test
 * driver inside.
 *
 * @packageDocumentation
 */
import { copyFileSync, mkdirSync, rmSync } from "node:fs";
import { resolve } from "node:path";
import { browser } from "@wdio/globals";
import {
  OUTPUT,
  PREFERENCES,
  PROFILES,
  PROGRAM,
  SAMPLE,
  SAMPLE_SCRIPT,
  SCRIPT,
  SENT_COMMANDS,
  SETTINGS,
  SETTINGS_FILE,
} from "./support/paths";

mkdirSync(SETTINGS, { recursive: true });
// The app starts as after its installation
rmSync(PREFERENCES, { force: true });
rmSync(PROFILES, { recursive: true, force: true });

// The app inherits this. Next to it is the stand-in for komorebic, which looks nowhere else
process.env["KOMOREBI_CONFIG_HOME"] = SETTINGS;
// The only folder where a build for development changes settings
process.env["DAPPLE_INVENTED_SETTINGS"] = SETTINGS;
// Where the stand-in writes down what would change something
process.env["DAPPLE_SENT_COMMANDS"] = SENT_COMMANDS;

/** The settings of the test runner. */
export const config: WebdriverIO.Config = {
  runner: "local",
  specs: ["./specs/**/*.e2e.ts"],
  // All tests share the screen, so only one app runs at a time
  maxInstances: 1,
  capabilities: [{ browserName: "tauri", "tauri:options": { application: PROGRAM } } as WebdriverIO.Capabilities],
  services: [["@wdio/tauri-service", { driverProvider: "embedded" }]],
  framework: "mocha",
  mochaOpts: { ui: "bdd", timeout: 60_000 },
  reporters: ["spec"],
  logLevel: "warn",
  outputDir: resolve(OUTPUT, "logs"),

  // Without a chosen window, the service asks a plugin the app doesn't have which one is in front,
  // and waits five seconds for it before each lookup of an element
  before: async () => {
    await browser.switchToWindow("main");
    copyFileSync(SAMPLE, SETTINGS_FILE);
    copyFileSync(SAMPLE_SCRIPT, SCRIPT);
    // All test files share one app. Loading the window again gives each one a fresh start
    await browser.refresh();
  },

  // Keeps a screenshot of the window when a test fails
  afterTest: async (test, _context, { passed }) => {
    if (!passed) await browser.saveScreenshot(resolve(OUTPUT, `${test.title.replaceAll(/\W+/g, "-")}.png`));
  },
};
