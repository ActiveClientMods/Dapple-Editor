<!-- A setting that can have one of several kinds of values. The kind is chosen beside its name. -->
<script lang="ts">
  import type { Setting } from "../../backend/generated/Setting";
  import { isShort, variantOf } from "../../settings/kinds";
  import type { SettingsPath } from "../../settings/values";
  import type { Editor } from "../../state/editor.svelte";
  import Field from "./Field.svelte";
  import ResetButton from "./ResetButton.svelte";
  import RowInside from "./RowInside.svelte";
  import RowLabel from "./RowLabel.svelte";
  import { rowId } from "./target";
  import VariantSelect from "./VariantSelect.svelte";

  /** What the row needs. */
  interface Props {
    /** Changes the settings. */
    editor: Editor;
    /** The way to the setting. */
    path: SettingsPath;
    /** The setting. */
    setting: Setting;
  }

  const { editor, path, setting }: Props = $props();
  const id = $props.id();
  const variants = $derived(setting.kind.kind === "variants" ? setting.kind.variants : []);
  const value = $derived(editor.valueAt(path) ?? setting.default ?? undefined);
  const kind = $derived(value === undefined ? undefined : variantOf(variants, value)?.kind);
</script>

{#snippet field()}
  {#if kind}
    {#key kind}<Field {editor} {path} {kind} fallback={setting.default} labelledby={id} />{/key}
  {/if}
{/snippet}

<div id={rowId(path)}>
  <div class="head">
    <RowLabel {id} {setting} value={editor.valueAt(path)} isChanged={editor.isChanged(path)} />
    <div class="fields">
      <VariantSelect {editor} {path} {variants} fallback={setting.default} labelledby={id} />
      {#if kind && isShort(kind)}{@render field()}{/if}
    </div>
    <ResetButton {editor} {path} {setting} />
  </div>
  {#if kind && !isShort(kind)}
    <RowInside hasRows={kind.kind === "group"}>{@render field()}</RowInside>
  {/if}
</div>

<style>
  .head {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto var(--field);
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4);
  }

  .head > :global(:last-child) {
    grid-area: 1 / 2;
  }

  .fields {
    display: grid;
    grid-column: 3;
    gap: var(--space-2);
    min-width: 0;
  }

  .fields > :global(button),
  .fields > :global(.number) {
    justify-self: end;
  }

  @container sheet (width < 28rem) {
    .head {
      grid-template-columns: minmax(0, 1fr) auto;
    }

    .fields {
      grid-area: 2 / 1 / auto / -1;
    }
  }
</style>
