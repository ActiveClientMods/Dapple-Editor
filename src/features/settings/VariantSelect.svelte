<!-- Chooses which kind of value a setting has. The old value goes on if it fits. -->
<script lang="ts">
  import type { JsonValue } from "../../backend/generated/serde_json/JsonValue";
  import type { Variant } from "../../backend/generated/Variant";
  import Select from "../../components/Select.svelte";
  import { convertValue, variantOf } from "../../settings/kinds";
  import type { SettingsPath } from "../../settings/values";
  import { nameVariants } from "../../settings/words";
  import type { Editor } from "../../state/editor.svelte";

  /** What the field needs. */
  interface Props {
    /** Changes the settings. */
    editor: Editor;
    /** The way to the value. */
    path: SettingsPath;
    /** The kinds that it can have. */
    variants: readonly Variant[];
    /** The value that komorebi uses without this one. */
    fallback?: JsonValue | null | undefined;
    /** The id of the element with its name. */
    labelledby: string;
  }

  const { editor, path, variants, fallback, labelledby }: Props = $props();
  const value = $derived(editor.valueAt(path) ?? fallback ?? undefined);
  const names = $derived(nameVariants(variants));
  const variant = $derived(value === undefined ? undefined : variantOf(variants, value));
</script>

<Select
  options={variants.map((one, index) => ({ text: names[index] ?? "", description: one.description ?? undefined }))}
  chosen={variant ? variants.indexOf(variant) : -1}
  otherwise={value === undefined ? "Not set" : "Something else"}
  {labelledby}
  onchange={(position: number) => {
    const other = variants[position];
    if (other) editor.set(path, convertValue(other.kind, value));
  }}
/>
