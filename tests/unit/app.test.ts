import { describe, expect, mock, test } from "bun:test";
import { fireEvent, render, screen } from "@testing-library/svelte";
import App from "../../src/App.svelte";
import type { Backend } from "../../src/backend/backend";
import type { SettingsFile } from "../../src/backend/generated/SettingsFile";
import { OpenFile } from "../../src/state/open-file.svelte";

const file: SettingsFile = { path: "C:\\a\\komorebi.json", text: "{}", mistake: null };

/**
 * Shows the whole window as it is after the start.
 *
 * @param findSettings - What is found at the start.
 * @param openInEditor - Opens the file in another program.
 * @returns A promise that is done when the start is over.
 */
async function start(
  findSettings: Backend["findSettings"],
  openInEditor: Backend["openInEditor"] = () => Promise.resolve(),
): Promise<void> {
  const backend: Backend = {
    writeLog: () => Promise.resolve(),
    openLog: () => Promise.resolve(),
    findSettings,
    chooseSettings: () => Promise.resolve(file),
    readSettingsAgain: () => Promise.resolve(file),
    openInEditor,
  };
  const openFile = new OpenFile(backend);
  render(App, { backend, openFile });
  await openFile.find();
}

describe("Given komorebi without a settings file", () => {
  describe("When the app starts and the user chooses a file", () => {
    test("Then the window says so, and shows the chosen file", async () => {
      await start(() => Promise.resolve(null));
      expect(await screen.findByRole("heading", { name: "komorebi has no settings file yet" })).toBeTruthy();

      await fireEvent.click(screen.getByRole("button", { name: "Choose a file" }));

      expect(await screen.findByText(file.path)).toBeTruthy();
      expect(screen.getByRole("heading", { name: "Settings file" })).toBeTruthy();
    });
  });
});

describe("Given a computer without komorebi", () => {
  describe("When the app starts", () => {
    test("Then the window says why there is no file", async () => {
      // eslint-disable-next-line @typescript-eslint/prefer-promise-reject-errors -- Tauri rejects with the text from Rust
      await start(() => Promise.reject("Dapple can't find komorebic."));
      expect((await screen.findByRole("alert")).textContent.trim()).toBe("Dapple can't find komorebic.");
      expect(screen.queryByText(/quickstart/)).toBeNull();
    });
  });
});

describe("Given a settings file with a mistake", () => {
  describe("When the app starts", () => {
    test("Then the window says what is wrong and opens the file in an editor", async () => {
      const mistake = { message: "The file has a mistake in line 1.", line: 1 };
      const openInEditor = mock(() => Promise.resolve());
      await start(() => Promise.resolve({ ...file, text: "{", mistake }), openInEditor);
      expect((await screen.findByRole("alert")).textContent.trim()).toBe(mistake.message);

      await fireEvent.click(screen.getByRole("button", { name: "Open in editor" }));

      expect(openInEditor).toHaveBeenCalledTimes(1);
    });
  });
});
