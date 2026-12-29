import { describe, expect, test } from "bun:test";
import { render, screen } from "@testing-library/svelte";
import PageHeading from "../../../src/components/PageHeading.svelte";

describe("Given a title and a summary", () => {
  describe("When the heading is shown", () => {
    test("Then the title is the main heading and the summary is below it", () => {
      render(PageHeading, { title: "Rules", summary: "Which windows komorebi leaves alone." });

      expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Rules");
      expect(screen.getByText("Which windows komorebi leaves alone.")).toBeTruthy();
    });
  });
});
