import { describe, expect, test } from "bun:test";
import { render, screen } from "@testing-library/svelte";
import FileText from "../../../../src/features/file/FileText.svelte";

const text = '{\r\n\t"a": 1\r\n\r\n\t"b": 2\r\n}';

/**
 * Finds what is shown as the text of the file, without the numbers of the lines.
 *
 * @returns The text.
 */
function shownText(): string {
  return Array.from(screen.getByRole("region").querySelectorAll("pre"), (line) => line.textContent).join("\n");
}

describe("Given the text of a file", () => {
  describe("When it is shown", () => {
    test("Then every line is there and has a number, and none is marked", () => {
      render(FileText, { text });
      expect(shownText()).toBe('{\n\t"a": 1\n\n\t"b": 2\n}');
      const numbers = Array.from(
        screen.getByRole("region").querySelectorAll("[aria-hidden]"),
        (one) => one.textContent,
      );
      expect(numbers).toEqual(["1", "2", "3", "4", "5"]);
      expect(screen.queryByRole("mark")).toBeNull();
    });
  });

  describe("When one of its lines has a mistake", () => {
    test("Then exactly this line is marked, and the text is the same", () => {
      render(FileText, { text, marks: new Map([[2, "problem" as const]]) });
      expect(screen.getByRole("mark").textContent).toBe('\t"a": 1');
      expect(shownText()).toBe('{\n\t"a": 1\n\n\t"b": 2\n}');
    });
  });
});
