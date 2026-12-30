import { describe, expect, test } from "bun:test";
import { fireEvent, screen, waitFor } from "@testing-library/svelte";
import { Mistakes } from "../../../../src/state/mistakes.svelte";
import type { FakeBackend } from "../../support/fake-backend";
import { FakeBackend as Backend } from "../../support/fake-backend";
import { describeSetting, WHOLE } from "../../support/settings";
import { startApp } from "../../support/start-app";

/**
 * Starts the app with one setting.
 *
 * @param mistakes - Mistakes of the window itself.
 * @returns The stand-in for the Rust part.
 */
async function start(mistakes?: Mistakes): Promise<FakeBackend> {
  const backend = new Backend({ border_width: 4 }, [describeSetting("border_width", WHOLE)]);
  await startApp(backend, mistakes);
  return backend;
}

describe("Given a mistake that nothing handled", () => {
  describe("When it happens", () => {
    test("Then the user hears of it until they put it away, and can go on", async () => {
      const mistakes = new Mistakes();
      await start(mistakes);
      expect(screen.queryByText(/^Dapple made a mistake/)).toBeNull();

      mistakes.notice();

      expect(await screen.findByText(/^Dapple made a mistake/)).toBeTruthy();
      expect(screen.getByRole("button", { name: "Open log" })).toBeTruthy();
      await fireEvent.click(screen.getByRole("button", { name: "Close" }));
      await waitFor(() => {
        expect(screen.queryByText(/^Dapple made a mistake/)).toBeNull();
      });
      expect(screen.getByRole("button", { name: "Borders" })).toBeTruthy();
    });
  });
});

describe("Given a page that can't be shown", () => {
  describe("When it is opened", () => {
    test("Then the window says so instead of staying empty, and can try it again", async () => {
      const backend = await start();
      const monitors = backend.profiles.list.bind(backend.profiles);
      // A part of the answer is missing, which the types usually prevent
      backend.profiles.list = () => Promise.resolve([undefined as never]);
      await fireEvent.click(await screen.findByRole("button", { name: "Profiles" }));

      expect(await screen.findByText(/It can't show the window/)).toBeTruthy();

      backend.profiles.list = monitors;
      await fireEvent.click(screen.getByRole("button", { name: "Try again" }));
      expect(await screen.findByRole("heading", { name: "Profiles", level: 1 })).toBeTruthy();
    });
  });
});
