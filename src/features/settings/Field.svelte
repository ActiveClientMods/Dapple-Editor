<!-- The field for one value, chosen by its kind. -->
<script lang="ts">
  import type { Choice } from "../../backend/generated/Choice";
  import type { Kind } from "../../backend/generated/Kind";
  import type { JsonValue } from "../../backend/generated/serde_json/JsonValue";
  import ColourField from "../../components/ColourField.svelte";
  import JsonField from "../../components/JsonField.svelte";
  import NumberField from "../../components/NumberField.svelte";
  import Select from "../../components/Select.svelte";
  import ShareField from "../../components/ShareField.svelte";
  import Switch from "../../components/Switch.svelte";
  import TextField from "../../components/TextField.svelte";
  import { toHex } from "../../settings/colours";
  import { isOwnCurve, toHandles } from "../../settings/curves";
  import { stepOf, toShare } from "../../settings/kinds";
  import { readChoices } from "../../settings/rules";
  import { isSame, type SettingsPath } from "../../settings/values";
  import { toText } from "../../settings/words";
  import type { Editor } from "../../state/editor.svelte";
  import CurveField from "../animations/CurveField.svelte";
  import RuleList from "../rules/RuleList.svelte";
  import ListField from "./ListField.svelte";
  import MapField from "./MapField.svelte";
  import SettingRows from "./SettingRows.svelte";
  import VariantField from "./VariantField.svelte";

  /** What the field needs. */
  interface Props {
    /** Changes the settings. */
    editor: Editor;
    /** The way to the value. */
    path: SettingsPath;
    /** Which values it can have. */
    kind: Kind;
    /** The value that komorebi uses without this one. */
    fallback?: JsonValue | null;
    /** The id of the element with its name. */
    labelledby: string;
  }

  const { editor, path, kind, fallback, labelledby }: Props = $props();
  const share = $derived(toShare(kind));
  const conditionChoices = $derived(kind.kind === "list" ? readChoices(kind.item) : undefined);
  const value = $derived(editor.valueAt(path) ?? fallback ?? undefined);

  /**
   * Describes a choice for the menu.
   *
   * @param choice - The choice.
   * @returns Its text, and what it means. A meaning is left out if it only repeats the text, or if it is
   * a drawing made of characters, which needs a fixed width.
   */
  function describeChoice(choice: Choice): { text: string; description: string | undefined } {
    const text = toText(choice.value);
    const description = choice.description ?? "";
    const isUseless = description.toLowerCase() === text.toLowerCase() || description.includes("```");
    return { text, description: isUseless ? undefined : description };
  }

  /**
   * Gives the setting another value.
   *
   * @param next - The value.
   */
  function set(next: JsonValue): void {
    editor.set(path, next);
  }
</script>

{#if kind.kind === "switch"}
  <Switch isOn={typeof value === "boolean" ? value : undefined} {labelledby} onchange={set} />
{:else if share}
  <ShareField {...share} value={typeof value === "number" ? value : undefined} {labelledby} onchange={set} />
{:else if kind.kind === "number"}
  <NumberField
    {...kind}
    {...kind.isWhole && { step: stepOf(path) }}
    value={typeof value === "number" ? value : undefined}
    {labelledby}
    onchange={set}
  />
{:else if kind.kind === "text" || kind.kind === "path"}
  <TextField
    value={typeof value === "string" ? value : undefined}
    isFile
    placeholder="Not set"
    {labelledby}
    onchange={set}
  />
{:else if kind.kind === "colour"}
  <ColourField value={value === undefined ? undefined : toHex(value)} {labelledby} onchange={set} />
{:else if kind.kind === "choice"}
  <Select
    options={kind.choices.map(describeChoice)}
    chosen={kind.choices.findIndex((choice) => isSame(choice.value, value))}
    otherwise={value === undefined ? "Not set" : JSON.stringify(value)}
    {labelledby}
    onchange={(position: number) => {
      const choice = kind.choices[position];
      if (choice) set(choice.value);
    }}
  />
{:else if kind.kind === "list" && conditionChoices}
  <RuleList {editor} {path} item={kind.item} choices={conditionChoices} {labelledby} />
{:else if isOwnCurve(kind)}
  <CurveField value={toHandles(value)} {labelledby} onchange={set} />
{:else if kind.kind === "list"}
  <ListField {editor} {path} {kind} {labelledby} />
{:else if kind.kind === "map"}
  <MapField {editor} {path} {kind} {labelledby} />
{:else if kind.kind === "group"}
  <SettingRows {editor} {path} settings={kind.settings} />
{:else if kind.kind === "variants"}
  <VariantField {editor} {path} variants={kind.variants} {fallback} {labelledby} />
{:else}
  <JsonField
    value={value === undefined ? undefined : JSON.stringify(value, null, 2)}
    {labelledby}
    onchange={(text: string) => {
      set(JSON.parse(text) as JsonValue);
    }}
  />
{/if}
