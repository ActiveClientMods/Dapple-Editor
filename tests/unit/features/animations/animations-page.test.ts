import { describe, expect, test } from "bun:test";
import { fireEvent, screen, waitFor, within } from "@testing-library/svelte";
import type { Kind } from "../../../../src/backend/generated/Kind";
import type { JsonObject } from "../../../../src/settings/values";
import { FakeBackend } from "../../support/fake-backend";
import { describeSetting, perKind, WHOLE } from "../../support/settings";
import { startApp } from "../../support/start-app";

/** The names of some curves. */
const STYLE: Kind = {
  kind: "choice",
  choices: ["Linear", "EaseInBack", "Unknown"].map((value) => ({ value, description: null, isOutdated: false })),
};

/** What komorebi says about animations. */
const ANIMATION: Kind = {
  kind: "group",
  refusesOthers: false,
  settings: [
    describeSetting("enabled", perKind({ kind: "switch" }), { default: false, isRequired: true }),
    describeSetting("duration", perKind(WHOLE), { default: 250 }),
    describeSetting("style", perKind(STYLE), { default: "Linear" }),
  ],
};

/**
 * Opens the page with the animations.
 *
 * @param animation - What the file says about them.
 * @returns The preview, and what stands for the Rust part.
 */
async function open(animation: JsonObject) {
  const backend = new FakeBackend({ animation }, [describeSetting("animation", ANIMATION)]);
  await startApp(backend);
  await fireEvent.click(await screen.findByRole("button", { name: "Animations" }));
  return { backend, preview: within(screen.getByRole("group", { name: "Preview" })) };
}

describe("Given the page with the animations", () => {
  describe("When nobody asks for it", () => {
    test("Then nothing plays", async () => {
      const { preview } = await open({ enabled: true });
      expect(preview.getByRole("button", { name: "Play" })).toBeTruthy();
      expect(document.querySelector(".dot")).toBeNull();
    });
  });

  describe("When the preview is played", () => {
    test("Then it can be stopped", async () => {
      const { preview } = await open({ enabled: true, duration: 1000 });
      await fireEvent.click(preview.getByRole("button", { name: "Play" }));
      await waitFor(() => {
        expect(document.querySelector(".dot")).toBeTruthy();
      });
      await fireEvent.click(preview.getByRole("button", { name: "Stop" }));
      expect(document.querySelector(".dot")).toBeNull();
      expect(preview.getByRole("button", { name: "Play" })).toBeTruthy();
    });

    test("Then it ends by itself with the windows at their new place", async () => {
      const { preview } = await open({ enabled: true, duration: 20 });
      await fireEvent.click(preview.getByRole("button", { name: "Play" }));
      const first = document.querySelector<HTMLElement>(".movement .window");
      await waitFor(() => {
        expect(first?.style.getPropertyValue("--shift")).toBe("1");
      });
      expect(preview.getByRole("button", { name: "Play" })).toBeTruthy();
    });
  });

  describe("When only one kind is on", () => {
    test("Then the preview of the other one says that it is off", async () => {
      const { preview } = await open({ enabled: { movement: true } });
      expect(preview.queryByText(/are off/)).toBeNull();
      await fireEvent.click(preview.getByRole("radio", { name: "Transparency" }));
      expect(preview.getByText("Animations for transparency are off.")).toBeTruthy();
    });
  });

  describe("When nobody knows the curve", () => {
    test("Then the preview says so and can't be played", async () => {
      const { preview } = await open({ enabled: true, style: "Unknown" });
      expect(preview.getByText("Dapple doesn't know how komorebi draws this curve.")).toBeTruthy();
      expect(preview.getByRole("button", { name: "Play" }).getAttribute("aria-disabled")).toBe("true");
    });
  });

  describe("When each kind gets a value of its own", () => {
    test("Then both start with the old one", async () => {
      const { backend } = await open({ enabled: true, duration: 90 });
      const kinds = screen.getByRole("combobox", { name: "Duration" });
      await fireEvent.change(kinds, { target: { value: "0" } });
      await waitFor(() => {
        expect(backend.current).toEqual({
          animation: { enabled: true, duration: { movement: 90, transparency: 90 } },
        });
      });
    });
  });
});
