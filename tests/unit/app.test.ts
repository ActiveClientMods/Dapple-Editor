import { describe, expect, mock, test } from "bun:test";
import { fireEvent, screen, waitFor } from "@testing-library/svelte";
import type { SettingsFile } from "../../src/backend/generated/SettingsFile";
import { fail } from "./support/fail";
import { FakeBackend } from "./support/fake-backend";
import { describeSetting, WHOLE } from "./support/settings";
import { startApp } from "./support/start-app";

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
  await startApp(backend);
  return backend;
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

  describe("When a setting is changed, undone, and live changes are turned off", () => {
    test("Then komorebi shows each step, and the file in the end", async () => {
      const backend = await start();
      const saved = backend.saved;
      await waitFor(() => {
        expect(backend.shown.at(-1)).toEqual(saved);
      });
      const field = await screen.findByRole("spinbutton", { name: "Default workspace padding" });
      await fireEvent.change(field, { target: { value: "7" } });
      await waitFor(() => {
        expect(backend.shown.at(-1)).toEqual({ ...saved, default_workspace_padding: 7 });
      });
      await fireEvent.keyDown(document.body, { key: "z", ctrlKey: true });
      await waitFor(() => {
        expect(backend.shown.at(-1)).toEqual(saved);
      });

      await fireEvent.change(field, { target: { value: "9" } });
      await fireEvent.click(screen.getByRole("button", { name: "Preferences" }));
      await fireEvent.click(await screen.findByRole("switch", { name: "Show changes in komorebi" }));
      await waitFor(() => {
        expect(backend.preferences.showsChanges).toBeFalse();
        expect(backend.shown.at(-1)).toEqual(saved);
      });
      expect(backend.current["default_workspace_padding"]).toBe(9);
    });
  });

  describe("When komorebi can't show a change", () => {
    test("Then the lower edge says why, and the change stays", async () => {
      const reason = "komorebi doesn't show your changes yet.";
      const backend = await start({ showChanges: () => fail(reason) });
      expect(await screen.findByText(reason)).toBeTruthy();
      const field = await screen.findByRole("spinbutton", { name: "Default workspace padding" });
      await fireEvent.change(field, { target: { value: "7" } });
      await waitFor(() => {
        expect(backend.current["default_workspace_padding"]).toBe(7);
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
      describeSettings.mockImplementationOnce(() => fail("komorebic took too long."));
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
      await start({ findSettings: () => fail("Dapple can't find komorebic.") });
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

describe("Given the search", () => {
  const field = () => screen.getByRole<HTMLInputElement>("searchbox", { name: "Search settings" });

  /**
   * Presses a key where the focus is.
   *
   * @param key - The key.
   * @param more - What is held down.
   */
  async function press(key: string, more: { ctrlKey?: boolean } = {}): Promise<void> {
    await fireEvent.keyDown(document.activeElement ?? document.body, { key, ...more });
  }

  describe("When something is found with the keyboard alone", () => {
    test("Then its page is shown, and the focus is in its field", async () => {
      await start();
      await screen.findByRole("heading", { name: "Monitors", level: 1 });
      await press("f", { ctrlKey: true });
      expect(document.activeElement).toBe(field());
      await fireEvent.input(field(), { target: { value: "width" } });
      expect(await screen.findByText("1 setting fits.", { selector: "[role=status]" })).toBeTruthy();
      await press("ArrowDown");
      expect(document.activeElement?.textContent).toContain("Border width");

      await fireEvent.click(document.activeElement ?? document.body);

      expect(await screen.findByRole("heading", { name: "Borders", level: 1 })).toBeTruthy();
      expect(document.activeElement).toBe(screen.getByRole("spinbutton", { name: "Border width" }));
      expect(field().value).toBe("");
    });

    test("Then Enter goes to the first result", async () => {
      await start();
      await screen.findByRole("heading", { name: "Monitors", level: 1 });
      await press("f", { ctrlKey: true });
      await fireEvent.input(field(), { target: { value: "brand" } });
      await press("Enter");
      expect(await screen.findByRole("heading", { name: "More", level: 1 })).toBeTruthy();
    });
  });

  describe("When it is ended with Escape", () => {
    test("Then the page is as before", async () => {
      await start();
      const heading = await screen.findByRole("heading", { name: "Monitors", level: 1 });
      await press("f", { ctrlKey: true });
      await fireEvent.input(field(), { target: { value: "nothing has this name" } });
      expect(await screen.findByText("No setting fits. Try fewer or other words.")).toBeTruthy();
      await press("Escape");
      await waitFor(() => {
        expect(screen.queryByRole("heading", { name: "Search" })).toBeNull();
      });
      expect(heading.isConnected).toBeTrue();
      expect(heading.closest("main")?.hidden).toBeFalse();
    });
  });
});
