import { describe, expect, test } from "bun:test";
import { fireEvent, screen, waitFor, within } from "@testing-library/svelte";
import type { Kind } from "../../../../src/backend/generated/Kind";
import type { JsonObject } from "../../../../src/settings/values";
import { FakeBackend } from "../../support/fake-backend";
import { describeSetting, perKind, WHOLE } from "../../support/settings";
import { startApp } from "../../support/start-app";

/** The names of some curves, or an own one. */
const STYLE: Kind = {
  kind: "variants",
  variants: [
    {
      title: null,
      description: null,
      kind: {
        kind: "choice",
        choices: ["Linear", "EaseInQuad", "Unknown"].map((value) => ({ value, description: null, isOutdated: false })),
      },
    },
    {
      title: "CubicBezier",
      description: null,
      kind: {
        kind: "list",
        item: { kind: "number", isWhole: false, smallest: null, largest: null },
        fewest: 4,
        most: 4,
      },
    },
  ],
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

describe("Given an own curve", () => {
  describe("When it takes the place of a named one", () => {
    test("Then it starts close to it", async () => {
      const { backend } = await open({ enabled: true, style: "EaseInQuad" });
      const kind = screen.getAllByRole("combobox", { name: "Style" })[1] ?? document.body;
      await fireEvent.change(kind, { target: { value: "1" } });
      await waitFor(() => {
        expect(backend.current).toEqual({ animation: { enabled: true, style: [0.11, 0, 0.5, 0] } });
      });
    });
  });

  describe("When a handle is moved with the arrow keys", () => {
    test("Then the file gets it once, when the key is let go", async () => {
      const { backend, preview } = await open({ enabled: true, style: { movement: [0.5, 0, 0.98, 1] } });
      const handle = preview.getByRole("button", { name: /^Second handle/ });
      for (let count = 0; count < 4; count += 1) await fireEvent.keyDown(handle, { key: "ArrowRight" });
      await fireEvent.keyDown(handle, { key: "ArrowDown", shiftKey: true });
      expect(handle.getAttribute("aria-label")).toBe("Second handle, time 1, value 0.9");
      expect(backend.current).toEqual(backend.saved);
      await fireEvent.keyUp(handle, { key: "ArrowDown" });
      await fireEvent.blur(handle);
      const moved = { animation: { enabled: true, style: { movement: [0.5, 0, 1, 0.9] } } };
      await waitFor(() => {
        expect(backend.current).toEqual(moved);
      });
      await fireEvent.click(screen.getByRole("button", { name: /^Undo/ }));
      await waitFor(() => {
        expect(backend.current).toEqual(backend.saved);
      });
      expect(handle.getAttribute("aria-label")).toBe("Second handle, time 0.98, value 1");
    });
  });

  describe("When a number is written", () => {
    test("Then the others stay, and a time has to be between the start and the end", async () => {
      const { backend } = await open({ enabled: true, style: [0.1, 0.2, 0.3, 0.4] });
      await fireEvent.change(screen.getByRole("spinbutton", { name: "First handle, value" }), {
        target: { value: "-2.5" },
      });
      await waitFor(() => {
        expect(backend.current).toEqual({ animation: { enabled: true, style: [0.1, -2.5, 0.3, 0.4] } });
      });
      await fireEvent.change(screen.getByRole("spinbutton", { name: "Second handle, time" }), {
        target: { value: "1.5" },
      });
      expect(screen.getByRole("alert").textContent).toBe("Write 1 or less.");
    });
  });

  describe("When the file has a time outside of the animation", () => {
    test("Then there is no preview, but the numbers can be corrected", async () => {
      const { preview } = await open({ enabled: true, style: [1.5, 0, 0.5, 1] });
      expect(preview.queryByRole("button", { name: /handle/ })).toBeNull();
      expect(screen.getByRole<HTMLInputElement>("spinbutton", { name: "First handle, time" }).value).toBe("1.5");
    });
  });
});
