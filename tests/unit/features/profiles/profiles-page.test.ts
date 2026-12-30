import { describe, expect, test } from "bun:test";
import { fireEvent, screen, waitFor } from "@testing-library/svelte";
import { fail } from "../../support/fail";
import { FakeBackend } from "../../support/fake-backend";
import { describeSetting, WHOLE } from "../../support/settings";
import { startApp } from "../../support/start-app";

/**
 * Starts the app and opens the page with the profiles.
 *
 * @param prepare - Changes the stand-in before the start.
 * @returns The stand-in for the Rust part.
 */
async function openPage(prepare: (backend: FakeBackend) => void = () => undefined): Promise<FakeBackend> {
  const backend = new FakeBackend({ border_width: 4 }, [describeSetting("border_width", WHOLE)]);
  prepare(backend);
  await startApp(backend);
  await openProfiles();
  return backend;
}

/** Opens the page with the profiles. */
async function openProfiles(): Promise<void> {
  await fireEvent.click(await screen.findByRole("button", { name: "Profiles" }));
}

/**
 * Keeps two profiles. The first one has the same settings as the file.
 *
 * @param backend - The stand-in for the Rust part.
 */
function keepTwo(backend: FakeBackend): void {
  backend.profiles.kept.set("Work", { border_width: 4 });
  backend.profiles.kept.set("Games", { border_width: 0 });
}

/**
 * Changes the width of the border on its own page.
 *
 * @param width - The new width.
 */
async function changeWidth(width: number): Promise<void> {
  await fireEvent.click(screen.getByRole("button", { name: "Borders" }));
  await fireEvent.change(screen.getByRole("spinbutton", { name: "Border width" }), {
    target: { value: String(width) },
  });
}

/**
 * The names of the profiles, with what is said about each of them.
 *
 * @returns The texts of the rows.
 */
function rows(): string[] {
  const titles = screen.queryAllByRole("listitem").flatMap((row) => row.querySelector("[aria-expanded]") ?? []);
  return titles.map((title) => title.textContent.replaceAll(/\s+/g, " ").trim());
}

/**
 * Whether a button can't be used.
 *
 * @param name - The name of the button.
 * @returns True if it is marked like that.
 */
function isDisabled(name: string): boolean {
  return screen.getByRole("button", { name }).getAttribute("aria-disabled") === "true";
}

describe("Given no profiles", () => {
  describe("When the settings are kept under a name", () => {
    test("Then the profile is in use, and the field is empty for the next one", async () => {
      const backend = await openPage();
      const field = screen.getByRole("textbox", { name: "Name of a new profile" });
      await fireEvent.input(field, { target: { value: " Work " } });
      await fireEvent.click(screen.getByRole("button", { name: "Add profile" }));

      await waitFor(() => {
        expect(rows()).toEqual(["Work In use"]);
      });
      expect(backend.profiles.kept.get("Work")).toEqual({ border_width: 4 });
      await waitFor(() => {
        expect((field as HTMLInputElement).value).toBe("");
      });
      expect(isDisabled("Use: Work")).toBe(true);
    });
  });

  describe("When a change waits", () => {
    test("Then the page says that the profile won't have it", async () => {
      await openPage();
      await changeWidth(7);
      await openProfiles();
      expect(screen.getByText(/^Your last changes aren't saved yet/)).toBeTruthy();
    });
  });
});

describe("Given two profiles", () => {
  describe("When the other one is compared and used", () => {
    test("Then the file has its settings, and that can be taken back", async () => {
      const backend = await openPage(keepTwo);
      await waitFor(() => {
        expect(rows()).toEqual(["Games", "Work In use"]);
      });
      await fireEvent.click(screen.getByRole("button", { name: "Games" }));
      expect((await screen.findByRole("region")).textContent).toContain('{"border_width":0}');

      await fireEvent.click(screen.getByRole("button", { name: "Use: Games" }));

      expect(await screen.findByText('"Games" is in use now.')).toBeTruthy();
      expect(backend.disk).toEqual({ border_width: 0 });
      await waitFor(() => {
        expect(rows()).toEqual(["Games In use", "Work"]);
      });

      await fireEvent.click(screen.getByRole("button", { name: "Bring the old version back" }));

      await waitFor(() => {
        expect(rows()).toEqual(["Games", "Work In use"]);
      });
      expect(backend.disk).toEqual({ border_width: 4 });
    });
  });

  describe("When something is saved after one was used", () => {
    test("Then the profile keeps its settings until it is updated", async () => {
      const backend = await openPage(keepTwo);
      await fireEvent.click(await screen.findByRole("button", { name: "Use: Games" }));
      await screen.findByText('"Games" is in use now.');
      await changeWidth(7);
      await fireEvent.click(screen.getByRole("button", { name: "Save" }));
      await screen.findByText("Saved.");
      await openProfiles();

      await waitFor(() => {
        expect(rows()).toEqual(["Games In use, your file has changed since", "Work"]);
      });
      expect(backend.profiles.kept.get("Games")).toEqual({ border_width: 0 });

      await fireEvent.click(screen.getByRole("button", { name: "Update: Games" }));

      await waitFor(() => {
        expect(rows()).toEqual(["Games In use", "Work"]);
      });
      expect(backend.profiles.kept.get("Games")).toEqual({ border_width: 7 });
    });
  });

  describe("When one is renamed", () => {
    test("Then a taken name is refused in the field, and a free one is used", async () => {
      const backend = await openPage(keepTwo);
      await fireEvent.click(await screen.findByRole("button", { name: "Rename: Games" }));
      const field = screen.getByRole("textbox", { name: "New name of Games" });
      expect((field as HTMLInputElement).value).toBe("Games");
      await fireEvent.input(field, { target: { value: "Work" } });
      await fireEvent.click(screen.getByRole("button", { name: "Rename" }));
      expect((await screen.findByRole("alert")).textContent.trim()).toBe("There is already a profile with this name.");

      await fireEvent.input(field, { target: { value: "Play" } });
      expect(screen.queryByRole("alert")).toBeNull();
      await fireEvent.click(screen.getByRole("button", { name: "Rename" }));

      await waitFor(() => {
        expect(rows()).toEqual(["Play", "Work In use"]);
      });
      expect(backend.profiles.kept.get("Play")).toEqual({ border_width: 0 });
      await waitFor(() => {
        expect(document.activeElement?.getAttribute("aria-label")).toBe("Rename: Play");
      });
    });

    test("Then Escape keeps the old name, and the button has the focus again", async () => {
      await openPage(keepTwo);
      await fireEvent.click(await screen.findByRole("button", { name: "Rename: Games" }));
      await fireEvent.keyDown(screen.getByRole("textbox", { name: "New name of Games" }), { key: "Escape" });
      expect(rows()).toEqual(["Games", "Work In use"]);
      await waitFor(() => {
        expect(document.activeElement?.getAttribute("aria-label")).toBe("Rename: Games");
      });
    });
  });

  describe("When one is deleted", () => {
    test("Then only the other one is left, and the settings stay", async () => {
      const backend = await openPage(keepTwo);
      await fireEvent.click(await screen.findByRole("button", { name: "Delete: Work" }));
      await waitFor(() => {
        expect(rows()).toEqual(["Games"]);
      });
      expect(backend.disk).toEqual({ border_width: 4 });
    });
  });

  describe("When Windows refuses to change one", () => {
    test("Then the reason is shown, and both are still there", async () => {
      await openPage((backend) => {
        keepTwo(backend);
        backend.profiles.delete = () => fail("Windows denies it.");
      });
      await fireEvent.click(await screen.findByRole("button", { name: "Delete: Work" }));
      expect((await screen.findByRole("alert")).textContent.trim()).toBe("Windows denies it.");
      expect(rows()).toHaveLength(2);
    });
  });

  describe("When komorebi doesn't accept one", () => {
    test("Then the lower edge says why, and the file stays", async () => {
      const backend = await openPage((prepared) => {
        keepTwo(prepared);
        prepared.profiles.use = () => fail('"Games" can\'t be used.');
      });
      await fireEvent.click(await screen.findByRole("button", { name: "Use: Games" }));
      expect((await screen.findByRole("alert")).textContent.trim()).toBe('"Games" can\'t be used.');
      expect(backend.disk).toEqual({ border_width: 4 });
    });
  });

  describe("When one is used and the next one can't be", () => {
    test("Then only the reason is told, and no longer what went well before", async () => {
      const backend = await openPage(keepTwo);
      await fireEvent.click(await screen.findByRole("button", { name: "Use: Games" }));
      await screen.findByText('"Games" is in use now.');
      backend.profiles.use = () => fail('"Work" can\'t be used.');
      await waitFor(() => {
        expect(isDisabled("Use: Work")).toBe(false);
      });
      await fireEvent.click(screen.getByRole("button", { name: "Use: Work" }));
      await screen.findByText('"Work" can\'t be used.');
      expect(screen.queryByText('"Games" is in use now.')).toBeNull();
      expect(screen.getByRole("button", { name: "Bring the old version back" })).toBeTruthy();
    });
  });

  describe("When the user wants to see the files", () => {
    test("Then the folder is opened", async () => {
      const backend = await openPage(keepTwo);
      await fireEvent.click(screen.getByRole("button", { name: "Open the folder" }));
      expect(backend.profiles.timesOpened).toBe(1);
    });
  });
});
