import { describe, expect, test } from "bun:test";
import { render, screen } from "@testing-library/svelte";
import Notice from "../../../src/components/Notice.svelte";

describe("Given a problem", () => {
  describe("When it appears", () => {
    test("Then screen readers read it aloud", () => {
      render(Notice, { text: "The disk is full." });

      expect(screen.getByRole("alert").textContent.trim()).toBe("The disk is full.");
    });
  });
});

describe("Given a warning", () => {
  describe("When it appears", () => {
    test("Then it is there without an interruption", () => {
      render(Notice, { kind: "warning", text: "komorebi isn't running." });

      expect(screen.getByText("komorebi isn't running.")).toBeTruthy();
      expect(screen.queryByRole("alert")).toBeNull();
    });
  });
});
