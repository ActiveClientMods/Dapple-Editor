/**
 * Reads and describes rules, which tell komorebi how to treat some windows.
 *
 * @packageDocumentation
 */
import type { Kind } from "../backend/generated/Kind";
import type { OpenWindow } from "../backend/generated/OpenWindow";
import type { JsonValue } from "../backend/generated/serde_json/JsonValue";
import { isObject } from "./values";
import { splitWords, toText } from "./words";

/** One thing that has to be true for a window. */
export interface Condition {
  /** What of the window is compared, such as `Exe`. */
  readonly kind: string;
  /** How it is compared, such as `Equals`. */
  readonly comparison: string;
  /** The text it is compared with. */
  readonly text: string;
}

/** What a condition can have in the installed komorebi. */
export interface ConditionChoices {
  /** What can be compared. */
  readonly kinds: readonly string[];
  /** How it can be compared. */
  readonly comparisons: readonly string[];
}

/** How komorebi compares if a rule doesn't say it. */
const OLD_COMPARISON = "Legacy";

/** The words for what is compared. */
const KINDS: Readonly<Record<string, string>> = {
  Exe: "Program",
  Class: "Class",
  Title: "Title",
  Path: "Path",
};

/** The words for how it is compared. */
const COMPARISONS: Readonly<Record<string, string>> = {
  Legacy: "fits in the old way",
  Equals: "is",
  StartsWith: "starts with",
  EndsWith: "ends with",
  Contains: "contains",
  Regex: "fits the pattern",
  DoesNotEqual: "is not",
  DoesNotStartWith: "doesn't start with",
  DoesNotEndWith: "doesn't end with",
  DoesNotContain: "doesn't contain",
};

/**
 * Names what a condition compares.
 *
 * @param kind - The value in the file.
 * @returns A word such as "Program".
 */
export function nameKind(kind: string): string {
  return KINDS[kind] ?? splitWords(kind);
}

/**
 * Names how a condition compares.
 *
 * @param comparison - The value in the file.
 * @returns Words such as "starts with".
 */
export function nameComparison(comparison: string): string {
  return COMPARISONS[comparison] ?? splitWords(comparison).toLowerCase();
}

/**
 * Finds out what a condition can have, if a list holds rules at all.
 *
 * @param item - The kind of the elements of the list.
 * @returns The choices, or nothing if the elements are something else.
 */
export function readChoices(item: Kind): ConditionChoices | undefined {
  if (item.kind !== "variants") return undefined;
  const condition = item.variants.map(({ kind }) => kind).find((kind) => kind.kind === "group");
  const isList = item.variants.some(({ kind }) => kind.kind === "list" && kind.item.kind === "group");
  const choicesOf = (name: string) => {
    const kind = condition?.settings.find((setting) => setting.name === name)?.kind;
    return kind?.kind === "choice" ? kind.choices.map(({ value }) => toText(value)) : undefined;
  };
  const kinds = choicesOf("kind");
  const comparisons = choicesOf("matching_strategy");
  return isList && kinds && comparisons ? { kinds, comparisons } : undefined;
}

/**
 * Reads a condition.
 *
 * @param value - The value from the file.
 * @returns The condition, or nothing if it has another form.
 */
function readCondition(value: JsonValue): Condition | undefined {
  if (!isObject(value)) return undefined;
  const { kind, id, matching_strategy: comparison } = value;
  const written = comparison ?? OLD_COMPARISON;
  if (typeof kind !== "string" || typeof id !== "string" || typeof written !== "string") return undefined;
  return { kind, text: id, comparison: written };
}

/**
 * Reads a rule. All of its conditions have to be true for a window.
 *
 * @param value - The value from the file. A rule with one condition can be without a list.
 * @returns The conditions, or nothing if one of them has another form.
 */
export function readRule(value: JsonValue): Condition[] | undefined {
  const conditions = (Array.isArray(value) ? value : [value]).map(readCondition);
  return conditions.every((condition) => condition !== undefined) ? conditions : undefined;
}

/**
 * Writes a condition for the file.
 *
 * @param condition - The condition.
 * @returns The value.
 */
export function writeCondition({ kind, comparison, text }: Condition): JsonValue {
  return { kind, id: text, matching_strategy: comparison };
}

/**
 * Finds what a condition can compare of a window.
 *
 * @param window - The window.
 * @param kind - What is compared, such as `Exe`.
 * @returns The text, or nothing if nobody knows it. komorebi doesn't tell the path of a program.
 */
export function textOf(window: OpenWindow, kind: string): string | undefined {
  const texts: Readonly<Record<string, string>> = { Exe: window.exe, Class: window.class, Title: window.title };
  return texts[kind];
}
