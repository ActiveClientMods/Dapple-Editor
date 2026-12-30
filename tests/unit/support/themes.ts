import type { Kind } from "../../../src/backend/generated/Kind";
import { describeSetting } from "./settings";

/** The names of the colours that an invented theme uses for borders and tabs. */
const ROLES: Readonly<Record<string, Readonly<Record<string, string>>>> = {
  Catppuccin: { single_border: "Blue", stack_border: "Green", stackbar_background: "Base" },
  Base16: { single_border: "Base0D" },
  Custom: { single_border: "Base0D" },
};

/**
 * Describes the three kinds of themes.
 *
 * @returns The kind.
 */
export function inventThemes(): Kind {
  const palettes = Object.entries(ROLES).map(([title, roles]) => ({
    title,
    description: null,
    kind: {
      kind: "group" as const,
      refusesOthers: false,
      settings: [
        describeSetting(
          "palette",
          { kind: "choice", choices: [{ value: title, description: null, isOutdated: false }] },
          { isRequired: true },
        ),
        ...Object.entries(roles).map(([role, colour]) => describeSetting(role, { kind: "text" }, { default: colour })),
      ],
    },
  }));
  return { kind: "variants", variants: palettes };
}
