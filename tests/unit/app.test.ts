import { describe, expect, mock, test } from "bun:test";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import App from "../../src/App.svelte";
import type { SettingsFile } from "../../src/backend/generated/SettingsFile";
import { Descriptions } from "../../src/state/descriptions.svelte";
import { OpenFile } from "../../src/state/open-file.svelte";
import { FakeBackend } from "./support/fake-backend";
import { describeSetting, WHOLE } from "./support/settings";

/**
 * Shows the whole window as it is after the start.
 *
 * @param replaced - What the Rust part does instead of opening a file with a border and an unknown name.
 * @returns The stand-in for the Rust part.
 */
async function start(replaced: Partial<FakeBackend> = {}): Promise<FakeBackend> {
  const settings = [
    describeSetting("border_width", WHOLE),
    describeSetting("default_workspace_padding", WHOLE),
    describeSetting("brand_new", WHOLE),
  ];
  const backend = Object.assign(new FakeBackend({ border_width: 4, my_note: "kept" }, settings), replaced);
  const openFile = new OpenFile(backend);
  const descriptions = new Descriptions(backend);
  render(App, { backend, openFile, descriptions });
  await Promise.all([openFile.find(), descriptions.load()]);
  return backend;
}

/**
 * Fails as the Rust part does, with a sentence.
 *
 * @param reason - The sentence.
 * @returns What fails.
 */
function failWith(reason: string): () => Promise<never> {
  // eslint-disable-next-line @typescript-eslint/prefer-promise-reject-errors -- Tauri rejects with the text from Rust
  return () => Promise.reject(reason);
}

describe("Given a settings file", () => {
  describe("When the app starts", () => {
    test("Then the first page is shown with its settings", async () => {
      await start();
      expect(await screen.findByRole("heading", { name: "Monitors", level: 1 })).toBeTruthy();
      expect(screen.getByRole("button", { name: "Monitors" }).getAttribute("aria-current")).toBe("page");
      expect(screen.getByRole("spinbutton", { name: "Default workspace padding" })).toBeTruthy();
    });
  });

  describe("When a setting is changed and undone with the keyboard", () => {
    test("Then the navigation counts the change until it is gone", async () => {
      const backend = await start();
      await fireEvent.click(await screen.findByRole("button", { name: "Borders" }));
      await fireEvent.change(screen.getByRole("spinbutton", { name: "Border width" }), { target: { value: "7" } });
      expect(await screen.findByRole("button", { name: "Borders 1 change" })).toBeTruthy();

      await fireEvent.keyDown(document.body, { key: "z", ctrlKey: true });
      expect(await screen.findByRole("button", { name: "Borders" })).toBeTruthy();
      expect(backend.current).toEqual({ border_width: 4, my_note: "kept" });

      await fireEvent.keyDown(document.body, { key: "Z", ctrlKey: true, shiftKey: true });
      await waitFor(() => {
        expect(backend.current["border_width"]).toBe(7);
      });
    });
  });

  describe("When Ctrl+Z is pressed inside of a text", () => {
    test("Then it belongs to the text", async () => {
      const backend = await start();
      const field = await screen.findByRole("spinbutton", { name: "Default workspace padding" });
      await fireEvent.change(field, { target: { value: "7" } });
      await waitFor(() => {
        expect(backend.current["default_workspace_padding"]).toBe(7);
      });
      await fireEvent.keyDown(field, { key: "z", ctrlKey: true });
      expect(backend.current["default_workspace_padding"]).toBe(7);
    });
  });

  describe("When the page for everything else is opened", () => {
    test("Then new settings and unknown names are there", async () => {
      await start();
      await fireEvent.click(await screen.findByRole("button", { name: "More" }));
      expect(screen.getByRole("spinbutton", { name: "Brand new" })).toBeTruthy();
      expect(screen.getByRole("heading", { name: "Unknown to komorebi" })).toBeTruthy();
      expect(screen.getByRole<HTMLTextAreaElement>("textbox", { name: "My note" }).value).toBe('"kept"');
    });
  });
});

describe("Given a komorebi that can't describe its settings", () => {
  describe("When the app starts and the user tries again", () => {
    test("Then the window shows the file and the reason, and the pages as soon as it works", async () => {
      const describeSettings = mock(() => Promise.resolve([describeSetting("monitors", WHOLE)]));
      describeSettings.mockImplementationOnce(failWith("komorebic took too long."));
      await start({ describeSettings });
      expect((await screen.findByRole("alert")).textContent.trim()).toBe("komorebic took too long.");
      expect(screen.getByRole("heading", { name: "Settings file" })).toBeTruthy();

      await fireEvent.click(screen.getByRole("button", { name: "Try again" }));

      expect(await screen.findByRole("heading", { name: "Monitors", level: 1 })).toBeTruthy();
    });
  });
});

describe("Given komorebi without a settings file", () => {
  describe("When the app starts and the user chooses a file", () => {
    test("Then the window says so, and opens the chosen file", async () => {
      const backend = await start({ findSettings: () => Promise.resolve(null) });
      expect(await screen.findByRole("heading", { name: "komorebi has no settings file yet" })).toBeTruthy();

      await fireEvent.click(screen.getByRole("button", { name: "Choose a file" }));

      expect(await screen.findByText(backend.view().path)).toBeTruthy();
      expect(screen.getByRole("heading", { name: "Monitors", level: 1 })).toBeTruthy();
    });
  });
});

describe("Given a computer without komorebi", () => {
  describe("When the app starts", () => {
    test("Then the window says why there is no file", async () => {
      await start({ findSettings: failWith("Dapple can't find komorebic.") });
      expect((await screen.findByRole("alert")).textContent.trim()).toBe("Dapple can't find komorebic.");
      expect(screen.queryByText(/quickstart/)).toBeNull();
    });
  });
});

describe("Given a settings file with a mistake", () => {
  describe("When the app starts", () => {
    test("Then the window says what is wrong and opens the file in an editor", async () => {
      const message = "The file has a mistake in line 1.";
      const file: SettingsFile = {
        path: "C:\\a\\komorebi.json",
        text: "{",
        content: { kind: "broken", message, line: 1 },
      };
      const openInEditor = mock(() => Promise.resolve());
      await start({ findSettings: () => Promise.resolve(file), openInEditor });
      expect((await screen.findByRole("alert")).textContent.trim()).toBe(message);

      await fireEvent.click(screen.getByRole("button", { name: "Open in editor" }));

      await waitFor(() => {
        expect(openInEditor).toHaveBeenCalledTimes(1);
      });
    });
  });
});
