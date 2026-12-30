<!-- A value that can be one of several kinds. First the kind is chosen, then the value. -->
<script lang="ts">
  import type { JsonValue } from "../../backend/generated/serde_json/JsonValue";
  import type { Variant } from "../../backend/generated/Variant";
  import { variantOf } from "../../settings/kinds";
  import type { SettingsPath } from "../../settings/values";
  import type { Editor } from "../../state/editor.svelte";
  import Field from "./Field.svelte";
  import VariantSelect from "./VariantSelect.svelte";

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
  const variant = $derived(value === undefined ? undefined : variantOf(variants, value));
</script>

<div>
  <VariantSelect {editor} {path} {variants} {fallback} {labelledby} />
  {#if variant}
    {#key variant}<Field {editor} {path} kind={variant.kind} {fallback} {labelledby} />{/key}
  {/if}
</div>

<style>
  div {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  div > :global(*) {
    flex: 1 0 100%;
    min-width: 0;
  }

  /* The kind and a value that fits on one line stand side by side */
  div > :global(.field) {
    flex: 0 1 var(--field);
  }
</style>
