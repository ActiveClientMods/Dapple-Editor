import type { ArgumentInfo } from "../backend/generated/ArgumentInfo";

/** A command of komorebi with everything that follows its name. */
export interface CommandLine {
  /** Its name. */
  readonly name: string;
  /** What follows it, one text for each part, as it is written. A part with spaces has its quotation marks. */
  readonly parts: readonly string[];
}

/** The parts of a command that are apart in the window. */
export interface SplitCommand {
  /** The name. */
  readonly name: string;
  /** One value for each argument that the command has. An empty one isn't written. */
  readonly values: readonly string[];
  /** What is left over, for example options such as `--trace`. */
  readonly others: string;
}

/**
 * Splits a command at its spaces, but not inside of quotation marks.
 *
 * @param text - The command, without the name of the program.
 * @returns Its name and its parts.
 */
export function readCommand(text: string): CommandLine {
  const [name = "", ...parts] = Array.from(text.matchAll(/(?:"[^"]*"?|[^\s"])+/g), ([part]) => part);
  return { name, parts };
}

/**
 * Finds the arguments of a command among its parts.
 *
 * @param text - The command.
 * @param info - What the command needs.
 * @returns The values of the arguments, and what doesn't belong to one.
 */
export function splitCommand(text: string, info: readonly ArgumentInfo[]): SplitCommand {
  const { name, parts } = readCommand(text);
  const option = parts.findIndex((part) => part.startsWith("--"));
  const count = Math.min(info.length, option < 0 ? parts.length : option);
  return {
    name,
    values: info.map((_, index) => (index < count ? unquote(parts[index] ?? "") : "")),
    others: parts.slice(count).join(" "),
  };
}

/**
 * Writes a command. Values after the first empty one are left out, as they would move to its place.
 *
 * @param command - Its parts.
 * @returns The command as one line.
 */
export function writeCommand({ name, values, others }: SplitCommand): string {
  const empty = values.indexOf("");
  const written = values.slice(0, empty < 0 ? values.length : empty).map(quote);
  return [name, ...written, others.trim()].filter((part) => part !== "").join(" ");
}

/**
 * Finds the first argument that a command needs and doesn't have.
 *
 * @param command - The command.
 * @param info - What it needs.
 * @returns The argument, or nothing if all are there.
 */
export function missingArgument(command: SplitCommand, info: readonly ArgumentInfo[]): ArgumentInfo | undefined {
  // Options could be the values in another order, which nobody can tell here
  if (command.others !== "") return undefined;
  return info.find(({ isOptional }, index) => !isOptional && command.values[index] === "");
}

/**
 * Starts a command with what is known about it: the first of the allowed values.
 *
 * @param name - The name of the command.
 * @param info - What it needs.
 * @returns The command as one line.
 */
export function startCommand(name: string, info: readonly ArgumentInfo[]): string {
  const values = info.map(({ isOptional, values: allowed }) => (isOptional ? "" : (allowed[0] ?? "")));
  return writeCommand({ name, values, others: "" });
}

/**
 * Makes the name of an argument readable.
 *
 * @param name - The name, such as `OPERATION_DIRECTION`.
 * @returns The name in words, such as "Operation direction".
 */
export function nameArgument(name: string): string {
  const words = name.toLowerCase().replaceAll(/[_-]+/g, " ").trim();
  return words.charAt(0).toUpperCase() + words.slice(1);
}

/**
 * Takes the quotation marks off a value.
 *
 * @param part - The value as it is written.
 * @returns The value.
 */
function unquote(part: string): string {
  return /^"[^"]*"$/.test(part) ? part.slice(1, -1) : part;
}

/**
 * Puts quotation marks around a value if it needs them.
 *
 * @param value - The value.
 * @returns The value as it is written.
 */
function quote(value: string): string {
  return /\s/.test(value) && !value.includes('"') ? `"${value}"` : value;
}
