import { describe, expect, mock, test } from "bun:test";
import { fireEvent, render, screen } from "@testing-library/svelte";
import OpenLog from "../../../../src/features/log/OpenLog.svelte";

describe("Given the button for the log", () => {
  describe("When it is pressed and the log opens", () => {
    test("Then nothing is said", async () => {
      const openLog = mock(() => Promise.resolve());
      render(OpenLog, { openLog });

      await fireEvent.click(screen.getByRole("button", { name: "Open log" }));

      expect(openLog).toHaveBeenCalledTimes(1);
      expect(screen.queryByRole("alert")).toBeNull();
    });
  });

  describe("When it is pressed and the log can't be opened", () => {
    test("Then the reason is shown until it works", async () => {
      const openLog = mock(() => Promise.resolve());
      // eslint-disable-next-line @typescript-eslint/prefer-promise-reject-errors -- Tauri rejects with the text from Rust
      openLog.mockImplementationOnce(() => Promise.reject("The log can't be opened."));
      render(OpenLog, { openLog });

      await fireEvent.click(screen.getByRole("button", { name: "Open log" }));
      expect((await screen.findByRole("alert")).textContent.trim()).toBe("The log can't be opened.");

      await fireEvent.click(screen.getByRole("button", { name: "Open log" }));
      expect(screen.queryByRole("alert")).toBeNull();
    });
  });
});
