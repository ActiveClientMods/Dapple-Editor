/**
 * Finds settings by a few words, however deep in the file they are.
 *
 * @packageDocumentation
 */
import type { Kind } from "../backend/generated/Kind";
import type { Setting } from "../backend/generated/Setting";
import type { JsonValue } from "../backend/generated/serde_json/JsonValue";
import { variantOf } from "./kinds";
import { otherSettings, pageOf } from "./pages";
import { readChoices } from "./rules";
import { isWorthShowing } from "./shown";
import { isObject, type SettingsPath, valueAt } from "./values";
import { toText, toWords } from "./words";

/** A setting that can be found. */
export interface FoundSetting {
  /** The way to it. Inside of an empty list it ends at the list. */
  readonly path: SettingsPath;
  /** Its name in the file. */
  readonly name: string;
  /** The page and the settings around it, in words. */
  readonly around: readonly string[];
  /** What komorebi says about it. */
  readonly description: string | null;
  /** Its possible values. */
  readonly values: readonly string[];
}

/** Settings that belong together, with what is around them. */
interface Part {
  /** The settings. */
  readonly settings: readonly Setting[];
  /** Their values. */
  readonly value: JsonValue | undefined;
  /** The way to them. */
  readonly path: SettingsPath;
  /** Whether they are inside of an empty list, so the way can't go on. */
  readonly isStuck: boolean;
  /** The page and the settings around them, in words. */
  readonly around: readonly string[];
}

/**
 * Lists everything that can be found.
 *
 * @param settings - All settings of komorebi.
 * @param whole - The values in the file.
 * @returns The settings, also those that the file doesn't have.
 */
export function listSettings(settings: readonly Setting[], whole: JsonValue): FoundSetting[] {
  const known = settings.flatMap((setting) =>
    listPart({ settings: [setting], value: whole, path: [], isStuck: false, around: [pageOf(setting.name)] }),
  );
  const { unknown } = otherSettings(settings, isObject(whole) ? Object.keys(whole) : []);
  const others = unknown.map((name) => ({ path: [name], name, around: [pageOf(name)], description: null, values: [] }));
  return [...known, ...others];
}

/**
 * Lists settings that belong together, and those inside of them.
 *
 * @param part - The settings.
 * @returns Everything in it that a page shows.
 */
function listPart({ settings, value, path, isStuck, around }: Part): FoundSetting[] {
  return settings.flatMap((setting) => {
    const { name, kind, description } = setting;
    const inside = valueAt(value, [name]);
    if (!isWorthShowing(setting, inside)) return [];
    const way = isStuck ? path : [...path, name];
    const found = { path: way, name, around, description, values: valuesOf(kind) };
    return [found, ...listInside(kind, { value: inside, path: way, isStuck, around: [...around, toWords(name)] })];
  });
}

/**
 * Lists what is inside of a value. Of a list, only the first element counts, as all have the same settings.
 *
 * @param kind - The kind of the value.
 * @param part - The value and what is around it.
 * @returns The settings.
 */
function listInside(kind: Kind, part: Omit<Part, "settings">): FoundSetting[] {
  switch (kind.kind) {
    case "group":
      return listPart({ ...part, settings: kind.settings });
    case "variants": {
      // Without a value, the page doesn't show the fields of any variant yet
      const variant = part.value === undefined ? undefined : variantOf(kind.variants, part.value);
      return variant ? listInside(variant.kind, part) : [];
    }
    case "list": {
      // The parts of a rule are no settings
      if (readChoices(kind.item)) return [];
      const first = valueAt(part.value, [0]);
      const isStuck = part.isStuck || first === undefined;
      return listInside(kind.item, { ...part, value: first, path: isStuck ? part.path : [...part.path, 0], isStuck });
    }
    default:
      return [];
  }
}

/**
 * Names the possible values of a setting.
 *
 * @param kind - Its kind.
 * @returns The values, or the names of its variants.
 */
function valuesOf(kind: Kind): string[] {
  if (kind.kind === "choice") return kind.choices.filter((one) => !one.isOutdated).map(({ value }) => toText(value));
  return kind.kind === "variants" ? kind.variants.flatMap(({ title }) => title ?? []) : [];
}

/**
 * Finds the settings that have all words.
 *
 * @param settings - Where to look.
 * @param query - The words, each at least a part of one. Upper and lower case are the same.
 * @returns The settings, first those whose name starts with the words, then those with the words in their
 *   name, in what is around them, and last in their explanation or values.
 */
export function search(settings: readonly FoundSetting[], query: string): FoundSetting[] {
  const wanted = query.trim().toLowerCase();
  const words = wanted.split(/\s+/);
  if (wanted === "") return [];
  const ranks: FoundSetting[][] = [[], [], [], []];
  for (const setting of settings) {
    const names = [toWords(setting.name).toLowerCase(), setting.name.toLowerCase()];
    const name = names.join(" ");
    const near = [name, ...setting.around].join(" ").toLowerCase();
    const all = [near, setting.description ?? "", ...setting.values].join(" ").toLowerCase();
    const hasWords = (text: string) => words.every((word) => text.includes(word));
    const rank = [names.some((one) => one.startsWith(wanted)), hasWords(name), hasWords(near), hasWords(all)].indexOf(
      true,
    );
    ranks[rank]?.push(setting);
  }
  return ranks.flat();
}
