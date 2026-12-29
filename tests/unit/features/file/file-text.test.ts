import { describe, expect, test } from "bun:test";
import { render, screen } from "@testing-library/svelte";
import FileText from "../../../../src/features/file/FileText.svelte";

const text = '{\r\n\t"a": 1\r\n\t"b": 2\r\n}';

/**
 * Finds what is shown as the text of the file, without the numbers of the lines.
 *
 * @returns The text.
 */
function shownText(): string | undefined {
  return screen.getByRole("region").querySelector("pre:last-child")?.textContent;
}

describe("Given the text of a file", () => {
  describe("When it is shown", () => {
    test("Then every line is there and has a number, and none is marked", () => {
      render(FileText, { text });
      expect(shownText()?.trimEnd()).toBe('{\n\t"a": 1\n\t"b": 2\n}');
      expect(screen.getByRole("region").querySelector("pre")?.textContent).toBe("1\n2\n3\n4");
      expect(screen.queryByRole("mark")).toBeNull();
    });
  });

  describe("When one of its lines has a mistake", () => {
    test("Then exactly this line is marked, and the text is the same", () => {
      render(FileText, { text, marked: 2 });
      expect(screen.getByRole("mark").textContent).toBe('\t"a": 1\n');
      expect(shownText()).toBe('{\n\t"a": 1\n\t"b": 2\n}');
    });
  });
});
