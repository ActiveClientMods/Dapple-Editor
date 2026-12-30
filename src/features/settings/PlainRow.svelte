<!-- A setting with one field. Most fields are beside the name, those that need space are below it. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Setting } from "../../backend/generated/Setting";
  import type { SettingsPath } from "../../settings/values";
  import type { Editor } from "../../state/editor.svelte";
  import Field from "./Field.svelte";
  import ResetButton from "./ResetButton.svelte";
  import RowLabel from "./RowLabel.svelte";
  import { rowId } from "./target";

  /** What the row needs. */
  interface Props {
    /** Changes the settings. */
    editor: Editor;
    /** The way to the setting. */
    path: SettingsPath;
    /** The setting. */
    setting: Setting;
    /** A field instead of the usual one. It gets the id of the element with the name. */
    own?: Snippet<[string]> | undefined;
  }

  /** Kinds whose text can be long. */
  const LONG = ["path", "other"];
  /** Kinds with a small field that has space beside every name. */
  const SMALL = ["switch", "number"];

  const { editor, path, setting, own }: Props = $props();
  const id = $props.id();
  const isBelow = $derived(own !== undefined || LONG.includes(setting.kind.kind));
</script>

<div class={["row", { below: isBelow, small: SMALL.includes(setting.kind.kind) }]} id={rowId(path)}>
  <RowLabel {id} {setting} value={editor.valueAt(path)} isChanged={editor.isChanged(path)} />
  <div class="field">
    {#if own}
      {@render own(id)}
    {:else}
      <Field {editor} {path} kind={setting.kind} fallback={setting.default} labelledby={id} />
    {/if}
  </div>
  <ResetButton {editor} {path} {setting} />
</div>

<style>
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto var(--field);
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4);
  }

  /* The button to reset is last for the keyboard, but stands before the field, so that all fields end at one line */
  .row > :global(:last-child) {
    grid-area: 1 / 2;
  }

  .field {
    display: grid;
    grid-column: 3;
    min-width: 0;
  }

  .small {
    grid-template-columns: minmax(0, 1fr) auto auto;
  }

  .below {
    grid-template-columns: minmax(0, 1fr) auto;
  }

  .small .field {
    justify-items: end;
  }

  .below .field {
    grid-area: 2 / 1 / auto / -1;
  }

  @container sheet (width < 28rem) {
    .row:not(.small) {
      grid-template-columns: minmax(0, 1fr) auto;
    }

    .row:not(.small) .field {
      grid-area: 2 / 1 / auto / -1;
    }
  }
</style>
