<!-- A picture with notes about it. They lie on its lower edge, so nothing below moves when one appears. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  /** What it shows. */
  interface Props {
    /** The sentences. Often there are none. */
    notes: readonly string[];
    /** The picture. */
    children: Snippet;
  }

  const { notes, children }: Props = $props();
</script>

<div class="pictured">
  {@render children()}
  {#if notes.length > 0}
    <div class="notes">
      {#each notes as note (note)}<p>{note}</p>{/each}
    </div>
  {/if}
</div>

<style>
  .pictured {
    position: relative;
  }

  .notes {
    position: absolute;
    inset-block-end: var(--space-2);
    inset-inline: var(--space-2);
    display: grid;
    gap: var(--space-1);
    width: fit-content;
    margin-inline: auto;
    padding: var(--space-1) var(--space-3);
    border: 1px solid var(--rule);
    border-radius: var(--radius-inner);
    background: var(--raised);
    box-shadow: var(--shadow-small);
    font: var(--type-small);
    text-align: center;
  }
</style>
