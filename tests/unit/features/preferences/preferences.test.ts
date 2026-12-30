import { describe, expect, test } from "bun:test";
import { fireEvent, screen, waitFor } from "@testing-library/svelte";
import { fail } from "../../support/fail";
import { FakeBackend } from "../../support/fake-backend";
import { describeSetting, WHOLE } from "../../support/settings";
import { startApp } from "../../support/start-app";

/**
 * Starts the app and opens the page.
 *
 * @param replaced - What the Rust part does instead.
 * @returns The stand-in for the Rust part.
 */
async function openPage(replaced: Partial<FakeBackend> = {}): Promise<FakeBackend> {
  const settings = [describeSetting("border_width", WHOLE)];
  const backend = Object.assign(new FakeBackend({ border_width: 4 }, settings), replaced);
  await startApp(backend);
  await fireEvent.click(await screen.findByRole("button", { name: "Preferences" }));
  return backend;
}

describe("Given the page for Dapple itself", () => {
  describe("When dark is chosen", () => {
    test("Then it is kept, and the settings file has no change", async () => {
      const backend = await openPage();
      expect(screen.getByRole<HTMLInputElement>("radio", { name: "Like Windows" }).checked).toBe(true);
      await fireEvent.click(screen.getByRole("radio", { name: "Dark" }));
      expect(backend.preferences.appearance).toBe("dark");
      expect(backend.view().content).toMatchObject({ changes: [] });
    });
  });

  describe("When another theme is chosen", () => {
    test("Then the window has it at once, and the settings file has no change", async () => {
      const backend = await openPage();
      expect(document.documentElement.dataset["theme"]).toBe("plain");
      await fireEvent.click(screen.getByRole("radio", { name: "Tokyo Night" }));
      expect(document.documentElement.dataset["theme"]).toBe("tokyoNight");
      expect(backend.preferences).toMatchObject({ theme: "tokyoNight", appearance: "windows" });
      expect(backend.view().content).toMatchObject({ changes: [] });
    });
  });

  describe("When the names in the file are turned off", () => {
    test("Then no setting shows them any more", async () => {
      await openPage();
      await fireEvent.click(screen.getByRole("button", { name: "Borders" }));
      expect(screen.getByText("border_width")).toBeTruthy();
      await fireEvent.click(screen.getByRole("button", { name: "Preferences" }));
      await fireEvent.click(screen.getByRole("switch", { name: "Names in the file" }));
      await fireEvent.click(screen.getByRole("button", { name: "Borders" }));
      expect(screen.getByText("Border width")).toBeTruthy();
      expect(screen.queryByText("border_width")).toBeNull();
    });
  });

  describe("When another number of backups is kept", () => {
    test("Then the page with them says so", async () => {
      const backend = await openPage();
      const field = screen.getByRole("spinbutton", { name: "Backups to keep" });
      await fireEvent.change(field, { target: { value: "25" } });
      expect(backend.preferences.keptBackups).toBe(25);
      await fireEvent.click(screen.getByRole("button", { name: "Backups" }));
      expect(screen.getByText(/and the last 25\./)).toBeTruthy();
    });
  });

  describe("When the last file should open at the start", () => {
    test("Then that is kept", async () => {
      const backend = await openPage();
      await fireEvent.click(screen.getByRole("radio", { name: "The last one" }));
      expect(backend.preferences.startFile).toBe("last");
    });
  });

  describe("When a change can't be saved", () => {
    test("Then the reason is shown, and the old choice counts", async () => {
      await openPage({ changePreferences: () => fail("Windows denies it.") });
      await fireEvent.click(screen.getByRole("radio", { name: "Dark" }));
      expect((await screen.findByRole("alert")).textContent.trim()).toBe("Windows denies it.");
      await waitFor(() => {
        expect(screen.getByRole<HTMLInputElement>("radio", { name: "Like Windows" }).checked).toBe(true);
      });
    });
  });
});

describe("Given preferences that couldn't be read", () => {
  describe("When the page is opened", () => {
    test("Then it says so", async () => {
      const backend = new FakeBackend();
      const { version, preferences } = await backend.describeDapple();
      await openPage({ describeDapple: () => Promise.resolve({ version, preferences, problem: "They are broken." }) });
      expect((await screen.findByRole("alert")).textContent.trim()).toBe("They are broken.");
    });
  });
});
