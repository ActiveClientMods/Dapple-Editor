import type { Kind } from "../backend/generated/Kind";
import type { PathStep } from "../backend/generated/PathStep";
import type { JsonValue } from "../backend/generated/serde_json/JsonValue";
import type { Variant } from "../backend/generated/Variant";
import { isOwnCurve, startingHandles } from "./curves";
import { isObject, isSame, type SettingsPath } from "./values";

/** A colour that is neither light nor dark, to start with. */
const FIRST_COLOUR = "#808080";

/** A number that is a part of a whole. */
interface Share {
  /** The smallest part. */
  readonly smallest: number;
  /** The largest part. */
  readonly largest: number;
}

/**
 * Finds out whether a number is a part of a whole, such as the share of a column.
 *
 * @param kind - What the value has to be.
 * @returns The limits of the part, or nothing if it is something else.
 */
export function toShare(kind: Kind): Share | undefined {
  if (kind.kind !== "number" || kind.isWhole) return undefined;
  const { smallest, largest } = kind;
  return smallest !== null && largest !== null && smallest >= 0 && largest <= 1 ? { smallest, largest } : undefined;
}

/** Kinds whose field fits on one line. */
const SHORT: readonly Kind["kind"][] = ["switch", "number", "text", "path", "colour", "choice"];

/**
 * Tells whether the field for a value fits on one line.
 *
 * @param kind - What the value has to be.
 * @returns Whether it does.
 */
export function isShort({ kind }: Kind): boolean {
  return SHORT.includes(kind);
}

/** Numbers where a step of 1 makes no difference that anybody could notice. */
const COARSE: ReadonlySet<PathStep | undefined> = new Set(["resize_delta", "slow_application_compensation_time"]);

/**
 * Chooses how far one step of a field for a whole number goes.
 *
 * @param path - The way to the number.
 * @returns The step.
 */
export function stepOf(path: SettingsPath): number {
  // Each kind of animation can have its own duration
  const isDuration = path.at(-1) === "duration" || path.at(-2) === "duration";
  return isDuration || COARSE.has(path.at(-1)) ? 10 : 1;
}

/**
 * Makes a value to start with. It fits its kind, so komorebi accepts it.
 *
 * @param kind - What the value has to be.
 * @returns The simplest value of this kind.
 */
export function startingValue(kind: Kind): JsonValue {
  switch (kind.kind) {
    case "switch":
      return false;
    case "number": {
      // With the smallest part, there would hardly be anything to see
      const share = toShare(kind);
      if (share) return (share.smallest + share.largest) / 2;
      return Math.min(Math.max(0, kind.smallest ?? 0), kind.largest ?? Infinity);
    }
    case "text":
    case "path":
      return "";
    case "colour":
      return FIRST_COLOUR;
    case "choice":
      return (kind.choices.find((choice) => !choice.isOutdated) ?? kind.choices[0])?.value ?? null;
    case "list":
      return Array.from({ length: kind.fewest ?? 0 }, () => startingValue(kind.item));
    case "map":
      return {};
    case "group": {
      const required = kind.settings.filter((setting) => setting.isRequired);
      return Object.fromEntries(
        required.map((setting) => [setting.name, setting.default ?? startingValue(setting.kind)]),
      );
    }
    case "variants":
      return kind.variants[0] ? startingValue(kind.variants[0].kind) : null;
    case "other":
      return null;
  }
}

/**
 * Tells whether a value has the form of a kind. Limits don't count, as a value outside of them still
 * belongs to this kind.
 *
 * @param kind - The kind.
 * @param value - The value.
 * @returns Whether it has its form.
 */
export function hasForm(kind: Kind, value: JsonValue): boolean {
  switch (kind.kind) {
    case "switch":
      return typeof value === "boolean";
    case "number":
      return typeof value === "number";
    case "text":
    case "path":
      return typeof value === "string";
    case "colour":
      return typeof value === "string" || (isObject(value) && "r" in value);
    case "choice":
      return kind.choices.some((choice) => isSame(choice.value, value));
    case "list":
      return Array.isArray(value);
    case "map":
      return isObject(value);
    case "group":
      return (
        isObject(value) &&
        kind.settings.every((setting) => {
          const inside = value[setting.name];
          if (setting.kind.kind !== "choice" || !setting.isRequired) return true;
          return inside !== undefined && hasForm(setting.kind, inside);
        }) &&
        (!kind.refusesOthers || Object.keys(value).every((name) => kind.settings.some((one) => one.name === name)))
      );
    case "variants":
      return variantOf(kind.variants, value) !== undefined;
    case "other":
      return true;
  }
}

/**
 * Finds the variant that a value belongs to.
 *
 * @param variants - The variants.
 * @param value - The value.
 * @returns The first one with its form, or nothing.
 */
export function variantOf(variants: readonly Variant[], value: JsonValue): Variant | undefined {
  return variants.find((variant) => hasForm(variant.kind, value));
}

/**
 * Finds the kind of a value inside of another one.
 *
 * @param kind - The kind of the outer value.
 * @param value - The outer value. It tells which variant is meant.
 * @param step - The name or position of the inner value.
 * @returns The kind of the inner value. For something unknown it is `other`.
 */
export function kindInside(kind: Kind, value: JsonValue, step: PathStep): Kind {
  switch (kind.kind) {
    case "group":
      return kind.settings.find((setting) => setting.name === step)?.kind ?? { kind: "other" };
    case "list":
    case "map":
      return kind.item;
    case "variants": {
      const variant = variantOf(kind.variants, value);
      return variant ? kindInside(variant.kind, value, step) : { kind: "other" };
    }
    default:
      return { kind: "other" };
  }
}

/**
 * Makes a value for another variant. If the old one fits somewhere, it goes on.
 *
 * @param kind - What the new value has to be.
 * @param old - The value until now, if there was one.
 * @returns The new value.
 */
export function convertValue(kind: Kind, old: JsonValue | undefined): JsonValue {
  if (isOwnCurve(kind)) return [...startingHandles(old)];
  if (old === undefined) return startingValue(kind);
  if (isObject(old)) {
    const values = Object.values(old);
    const [first] = values;
    return first !== undefined && values.every((value) => hasForm(kind, value)) ? first : startingValue(kind);
  }
  if (kind.kind === "group" && kind.settings.every((setting) => hasForm(setting.kind, old))) {
    return Object.fromEntries(kind.settings.map(({ name }) => [name, old]));
  }
  return startingValue(kind);
}
