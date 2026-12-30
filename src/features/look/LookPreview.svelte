<!-- How komorebi will draw borders, tabs and transparency, for whatever has the focus. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { type Focus, FOCUSES, readLook, visibleWidth } from "../../settings/look";
  import type { Editor } from "../../state/editor.svelte";
  import DesktopPicture from "./DesktopPicture.svelte";

  /** What the preview needs. */
  interface Props {
    /** Has the settings. */
    editor: Editor;
    /** What has the focus at first. */
    start: Focus;
  }

  /** The words for what has the focus. */
  const NAMES: Readonly<Record<Focus, string>> = {
    single: "Window",
    stack: "Stack",
    monocle: "Monocle",
    floating: "Floating",
  };

  const { editor, start }: Props = $props();
  const id = $props.id();
  let focus = $state<Focus>(untrack(() => start));
  const look = $derived(readLook(editor.whole, editor.settings));
</script>

<div class="preview" role="group" aria-label="Preview">
  <DesktopPicture {look} {focus} />
  <fieldset>
    <legend>With the focus</legend>
    {#each FOCUSES as one (one)}
      <label>
        <input class="unseen" type="radio" name={id} value={one} bind:group={focus} />
        {NAMES[one]}
      </label>
    {/each}
  </fieldset>
  {#if look.hasUnknownColours}
    <p>komorebi doesn't tell the colours of this theme, so borders and tabs are grey here.</p>
  {/if}
  {#if !look.border}
    <p>Borders are off.</p>
  {:else if visibleWidth(look.border) === 0}
    <p>With this width and offset, no border can be seen.</p>
  {/if}
</div>

<style>
  .preview {
    display: grid;
    gap: var(--space-2);
    min-width: 0;
  }

  fieldset {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    float: inline-start;
    padding: 0;
    padding-inline-end: var(--space-2);
    color: var(--text-muted);
  }

  label {
    position: relative;
    padding: var(--space-1) var(--space-2);
    border: 1px solid transparent;
    border-radius: var(--radius);
    cursor: pointer;
  }

  label:hover {
    background: var(--hover);
  }

  label:has(:checked) {
    border-color: var(--action);
    background: var(--selected);
  }

  label:has(:focus-visible) {
    outline: 2px solid var(--action);
    outline-offset: 2px;
  }

  p {
    color: var(--text-muted);
  }
</style>
