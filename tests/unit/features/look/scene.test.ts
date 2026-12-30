import { describe, expect, test } from "bun:test";
import { arrangeScene, DESKTOP } from "../../../../src/features/look/scene";
import { FOCUSES, readLook } from "../../../../src/settings/look";

describe("Given the desktop of the preview", () => {
  describe("When tabs are only shown on a stack", () => {
    test("Then only the stack has them, and its window makes space", () => {
      const look = readLook({ stackbar: { mode: "OnStack", label: "Title" } }, []);
      const [stack, other] = arrangeScene(look, "stack");
      expect(stack?.tabs.map(({ text, isOnTop }) => [text, isOnTop])).toEqual([
        ["Songs", true],
        ["To do", false],
      ]);
      expect(other?.tabs).toEqual([]);
      expect((stack?.around.top ?? 0) - (other?.around.top ?? 0)).toBe(50);
      expect(arrangeScene(look, "single").flatMap(({ tabs }) => tabs)).toEqual([]);
    });
  });

  describe("When the border is wide", () => {
    test("Then the window gets smaller, and its place stays", () => {
      const [window] = arrangeScene(readLook({ border_width: 20, border_offset: 5 }, []), "monocle");
      const [plain] = arrangeScene(readLook({ border: false }, []), "monocle");
      expect(window?.around).toEqual(plain?.window);
      expect(window?.window.left).toBe((plain?.window.left ?? 0) + 25);
    });
  });

  describe("When something else has the focus", () => {
    test("Then exactly one window has its colour, and all are inside", () => {
      for (const focus of FOCUSES) {
        const spots = arrangeScene(readLook({ stackbar: { mode: "Always" } }, []), focus);
        expect(spots.filter(({ state }) => state === focus)).toHaveLength(1);
        expect(spots.every(({ state }) => state === focus || state === "unfocused")).toBeTrue();
        for (const { around } of spots) {
          expect(around.left + around.width).toBeLessThanOrEqual(DESKTOP.width);
          expect(around.top + around.height).toBeLessThanOrEqual(DESKTOP.height);
        }
      }
    });
  });
});
