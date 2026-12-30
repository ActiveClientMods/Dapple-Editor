import { type ColorName, flavors } from "@catppuccin/palette";
import type { Kind } from "../backend/generated/Kind";
import type { JsonValue } from "../backend/generated/serde_json/JsonValue";
import { toHex } from "./colours";
import { kindInside } from "./kinds";
import { valueAt } from "./values";
import { toText } from "./words";

/**
 * Finds a colour of a theme.
 *
 * @param theme - The theme from the file.
 * @param kind - What komorebi says about themes. It has the defaults.
 * @param role - What the colour is for, such as `single_border`.
 * @returns The colour, or nothing if nobody knows it. komorebi only tells the names of the Base16 themes.
 */
export function themeColour(theme: JsonValue, kind: Kind | undefined, role: string): string | undefined {
  const variant = kind?.kind === "variants" ? kind.variants.find(({ kind: one }) => hasPalette(one, theme)) : undefined;
  const settings = variant?.kind.kind === "group" ? variant.kind.settings : [];
  const name = valueAt(theme, [role]) ?? settings.find((setting) => setting.name === role)?.default ?? undefined;
  if (typeof name !== "string") return undefined;
  switch (valueAt(theme, ["palette"])) {
    case "Catppuccin": {
      const flavour = toText(valueAt(theme, ["name"]) ?? "").toLowerCase();
      const colours = Object.entries(flavors).find(([one]) => one === flavour)?.[1].colors;
      return colours?.[name.toLowerCase() as ColorName]?.hex;
    }
    case "Custom": {
      // The palette writes `Base0D` as `base_0d`
      const colour = valueAt(theme, ["colours", name.toLowerCase().replace("base", "base_")]);
      return colour === undefined ? undefined : toHex(colour);
    }
    default:
      return undefined;
  }
}

/**
 * Tells whether a variant describes the palette of a theme.
 *
 * @param variant - The kind of the variant.
 * @param theme - The theme from the file.
 * @returns Whether both name the same palette.
 */
function hasPalette(variant: Kind, theme: JsonValue): boolean {
  const palette = kindInside(variant, theme, "palette");
  return palette.kind === "choice" && palette.choices.some(({ value }) => value === valueAt(theme, ["palette"]));
}
