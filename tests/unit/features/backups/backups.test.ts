import { describe, expect, test } from "bun:test";
import { fireEvent, screen, waitFor } from "@testing-library/svelte";
import { fail } from "../../support/fail";
import { FakeBackend } from "../../support/fake-backend";
import { describeSetting, WHOLE } from "../../support/settings";
import { startApp } from "../../support/start-app";

/**
 * Starts the app and opens the page with the earlier versions.
 *
 * @param replaced - What the Rust part does instead.
 * @returns The stand-in for the Rust part.
 */
async function openPage(replaced: Partial<FakeBackend> = {}): Promise<FakeBackend> {
  const backend = Object.assign(
    new FakeBackend({ border_width: 4 }, [describeSetting("border_width", WHOLE)]),
    replaced,
  );
  await startApp(backend);
  await fireEvent.click(await screen.findByRole("button", { name: "Backups" }));
  return backend;
}

/** Changes the width and saves it. */
async function save(): Promise<void> {
  await fireEvent.click(screen.getByRole("button", { name: "Borders" }));
  await fireEvent.change(screen.getByRole("spinbutton", { name: "Border width" }), { target: { value: "7" } });
  await fireEvent.click(screen.getByRole("button", { name: "Save" }));
  await screen.findByText("Saved.");
}

describe("Given a file that was never saved here", () => {
  describe("When the page with its versions is opened", () => {
    test("Then it says when there will be one", async () => {
      await openPage();
      expect(await screen.findByText(/There is none yet/)).toBeTruthy();
    });
  });
});

describe("Given a file that was saved", () => {
  describe("When its first version is compared and restored", () => {
    test("Then its lines are shown, and the disk has it again", async () => {
      const backend = await openPage();
      await save();
      await fireEvent.click(screen.getByRole("button", { name: "Backups" }));
      expect(await screen.findByText("First backup")).toBeTruthy();
      await fireEvent.click(screen.getByRole("button", { name: /^Until/ }));
      expect((await screen.findByRole("region")).textContent).toContain('{"border_width":4}');

      await fireEvent.click(screen.getByRole("button", { name: /^Restore/ }));

      expect(await screen.findByText("Restored.")).toBeTruthy();
      expect(backend.disk).toEqual({ border_width: 4 });
      await waitFor(() => {
        expect(screen.getAllByRole("button", { name: /^Restore/ })).toHaveLength(2);
      });
    });
  });

  describe("When the save is taken back at the lower edge", () => {
    test("Then the disk has the old version, until something changes", async () => {
      const backend = await openPage();
      await save();
      await fireEvent.click(screen.getByRole("button", { name: "Bring the old version back" }));
      expect(await screen.findByText("Restored.")).toBeTruthy();
      expect(backend.disk).toEqual({ border_width: 4 });

      await fireEvent.change(screen.getByRole("spinbutton", { name: "Border width" }), { target: { value: "8" } });
      await waitFor(() => {
        expect(screen.queryByRole("button", { name: "Bring the old version back" })).toBeNull();
      });
    });
  });
});

describe("Given two backups", () => {
  describe("When one of them is deleted", () => {
    test("Then only the other one is left, and the last save can't be taken back with it", async () => {
      const backend = await openPage();
      backend.versions.push({ border_width: 2 });
      await save();
      await fireEvent.click(screen.getByRole("button", { name: "Backups" }));
      const [newest] = await screen.findAllByRole("button", { name: /^Delete: / });
      if (!newest) throw new Error("There is no button to delete one.");

      await fireEvent.click(newest);

      await waitFor(() => {
        expect(screen.getAllByRole("button", { name: /^Restore/ })).toHaveLength(1);
      });
      expect(backend.versions).toEqual([{ border_width: 2 }, undefined]);
      expect(screen.queryByRole("button", { name: "Bring the old version back" })).toBeNull();
    });
  });

  describe("When all of them are deleted", () => {
    test("Then the list is empty, and the settings stay", async () => {
      const backend = await openPage();
      backend.versions.push({ border_width: 2 });
      await save();
      await fireEvent.click(screen.getByRole("button", { name: "Backups" }));

      await fireEvent.click(await screen.findByRole("button", { name: "Delete all backups" }));

      expect(await screen.findByText(/There is none yet/)).toBeTruthy();
      expect(screen.queryByRole("button", { name: "Delete all backups" })).toBeNull();
      expect(backend.disk).toEqual({ border_width: 7 });
    });
  });

  describe("When the user doesn't agree, or Windows doesn't", () => {
    test("Then all of them are still there, and only the second case has a reason", async () => {
      const answers = [() => Promise.resolve(false), () => fail("Windows denies it.")];
      const backend = await openPage({ deleteBackups: () => answers.shift()?.() ?? fail("Nobody asked.") });
      backend.versions.push({ border_width: 2 });
      await save();
      await fireEvent.click(screen.getByRole("button", { name: "Backups" }));

      await fireEvent.click(await screen.findByRole("button", { name: "Delete all backups" }));
      expect(screen.queryByRole("alert")).toBeNull();

      await fireEvent.click(screen.getByRole("button", { name: "Delete all backups" }));
      expect((await screen.findByRole("alert")).textContent.trim()).toBe("Windows denies it.");
      expect(screen.getAllByRole("button", { name: /^Restore/ })).toHaveLength(2);
    });
  });

  describe("When the user wants to keep another number of them", () => {
    test("Then the page leads to it", async () => {
      await openPage();
      await fireEvent.click(screen.getByRole("button", { name: "Choose how many to keep" }));
      expect(screen.getByRole("spinbutton", { name: "Backups to keep" })).toBeTruthy();
    });
  });
});

describe("Given a file with a mistake that was saved before", () => {
  describe("When the user restores an earlier version", () => {
    test("Then the settings can be edited again", async () => {
      const backend = new FakeBackend({ border_width: 4 }, [describeSetting("border_width", WHOLE)]);
      backend.versions.push({ border_width: 3 });
      const content = { kind: "broken" as const, message: "There is a mistake.", line: 1 };
      backend.findSettings = () => Promise.resolve({ ...backend.view(), content });
      await startApp(backend);

      await fireEvent.click(await screen.findByRole("button", { name: "Restore an earlier version" }));
      await fireEvent.click(await screen.findByRole("button", { name: /^Restore: / }));

      expect(await screen.findByRole("heading", { name: "Monitors", level: 1 })).toBeTruthy();
      expect(backend.disk).toEqual({ border_width: 3 });
    });
  });
});

describe("Given versions that can't be listed", () => {
  describe("When the page with them is opened", () => {
    test("Then it says why", async () => {
      await openPage({ listBackups: () => fail("Windows denies it.") });
      expect((await screen.findByRole("alert")).textContent.trim()).toBe("Windows denies it.");
    });
  });
});
