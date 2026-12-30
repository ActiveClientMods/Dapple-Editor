import { describe, expect, test } from "bun:test";
import { fireEvent, screen, waitFor } from "@testing-library/svelte";
import { FakeBackend } from "../../support/fake-backend";
import { describeSetting, WHOLE } from "../../support/settings";
import { startApp } from "../../support/start-app";

/**
 * Starts the app and changes the width. Then another program writes the file, and the user comes back.
 *
 * @param disk - What the other program leaves.
 * @returns The stand-in for the Rust part.
 */
async function meet(disk: FakeBackend["disk"]): Promise<FakeBackend> {
  const backend = new FakeBackend({ border_width: 4 }, [describeSetting("border_width", WHOLE)]);
  await startApp(backend);
  await fireEvent.click(await screen.findByRole("button", { name: "Borders" }));
  await fireEvent.change(screen.getByRole("spinbutton", { name: "Border width" }), { target: { value: "7" } });
  await screen.findByRole("button", { name: "Review 1 change" });
  backend.disk = disk;
  await fireEvent.focus(window);
  return backend;
}

describe("Given a change in a file that another program changed too", () => {
  describe("When the user loads the file and applies their change again", () => {
    test("Then both are in the window, and the question is gone", async () => {
      const backend = await meet({ border_width: 4, border_offset: 2 });
      await fireEvent.click(await screen.findByRole("button", { name: "Load it and apply my changes again" }));
      expect(await screen.findByText(/Your changes are in the new content now/)).toBeTruthy();
      expect(backend.current).toEqual({ border_width: 7, border_offset: 2 });
      expect(screen.queryByRole("button", { name: "Keep editing" })).toBeNull();
    });
  });

  describe("When the change doesn't fit any more", () => {
    test("Then it is named until the user closes the list", async () => {
      await meet({ border_width: 5 });
      await fireEvent.click(await screen.findByRole("button", { name: "Load it and apply my changes again" }));
      expect(await screen.findByText(/These changes were not made again/)).toBeTruthy();
      expect(screen.getByRole("status", { name: "Changes of the settings file on the disk" }).textContent).toMatch(
        /border_width.*4.*7/s,
      );
      await fireEvent.click(screen.getByRole("button", { name: "Close" }));
      expect(screen.queryByText(/These changes were not made again/)).toBeNull();
    });
  });

  describe("When the user loads the file and drops their change", () => {
    test("Then only the new content is there", async () => {
      const backend = await meet({ border_width: 5 });
      await fireEvent.click(await screen.findByRole("button", { name: "Load it and drop my changes" }));
      await waitFor(() => {
        expect(screen.getByRole<HTMLInputElement>("spinbutton", { name: "Border width" }).value).toBe("5");
      });
      expect(backend.disk).toEqual({ border_width: 5 });
    });
  });

  describe("When the user keeps editing and saves", () => {
    test("Then the question comes back, and the other change is still on the disk", async () => {
      const backend = await meet({ border_width: 5 });
      await fireEvent.click(await screen.findByRole("button", { name: "Keep editing" }));
      await waitFor(() => {
        expect(screen.queryByRole("button", { name: "Keep editing" })).toBeNull();
      });
      await fireEvent.click(screen.getByRole("button", { name: "Save" }));
      expect(await screen.findByRole("button", { name: "Keep editing" })).toBeTruthy();
      expect(backend.disk).toEqual({ border_width: 5 });
    });
  });
});

describe("Given a file that is gone", () => {
  describe("When the user comes back and it is there again", () => {
    test("Then the notice stays until then", async () => {
      const backend = await meet(undefined);
      expect(await screen.findByText(/isn't there any more/)).toBeTruthy();
      backend.disk = { border_width: 4 };
      await fireEvent.click(screen.getByRole("button", { name: "Look again" }));
      await waitFor(() => {
        expect(screen.queryByText(/isn't there any more/)).toBeNull();
      });
    });
  });
});
