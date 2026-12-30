<!-- A setting that holds others or a list. It opens to show them. -->
<script lang="ts">
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import { type Snippet, untrack } from "svelte";
  import type { Setting } from "../../backend/generated/Setting";
  import type { SettingsPath } from "../../settings/values";
  import { countEntries } from "../../settings/words";
  import type { Editor } from "../../state/editor.svelte";
  import Field from "./Field.svelte";
  import ResetButton from "./ResetButton.svelte";
  import RowInside from "./RowInside.svelte";
  import RowLabel from "./RowLabel.svelte";
  import { getTarget, isAround, rowId } from "./target";

  /** What the row needs. */
  interface Props {
    /** Changes the settings. */
    editor: Editor;
    /** The way to the setting. */
    path: SettingsPath;
    /** The setting. */
    setting: Setting;
    /** What is inside instead of the usual field. It gets the id of the element with the name. */
    own?: Snippet<[string]> | undefined;
  }

  const { editor, path, setting, own }: Props = $props();
  const id = $props.id();
  const target = getTarget();
  const value = $derived(editor.valueAt(path));
  let isOpen = $state(untrack(() => (path.length === 1 && value !== undefined) || isAround(path, target)));
</script>

<div id={rowId(path)}>
  <div class="head">
    <RowLabel
      {id}
      {setting}
      {value}
      isChanged={editor.isChanged(path)}
      {isOpen}
      ontoggle={() => {
        isOpen = !isOpen;
      }}
    />
    <span class={["state", { open: isOpen }]}>
      {value === undefined ? "" : countEntries(value)}
      <ChevronDown size="1rem" aria-hidden="true" />
    </span>
    <ResetButton {editor} {path} {setting} />
  </div>
  {#if isOpen}
    <RowInside hasRows={setting.kind.kind === "group"}>
      {#if own}
        {@render own(id)}
      {:else}
        <Field {editor} {path} kind={setting.kind} fallback={setting.default} labelledby={id} />
      {/if}
    </RowInside>
  {/if}
</div>

<style>
  .head {
    position: relative;
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4);
  }

  .head > :global(:last-child) {
    grid-area: 1 / 2;
  }

  .head:hover {
    background: var(--hover);
  }

  .state {
    display: flex;
    grid-column: 3;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-muted);
  }

  .state > :global(svg) {
    flex-shrink: 0;
    transition: transform var(--fast) var(--ease);
  }

  .open > :global(svg) {
    transform: rotate(180deg);
  }
</style>
