<!-- Keys as they are on a keyboard, one cap for each. -->
<script lang="ts">
  /** What it shows. */
  interface Props {
    /** The words on the keys. */
    words: readonly string[];
  }

  const { words }: Props = $props();
</script>

<span class="keys">
  {#each words as word, index (index)}{#if index > 0}<span class="unseen">+</span>{/if}<kbd>{word}</kbd>{/each}
</span>

<style>
  .keys {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  kbd {
    display: inline-grid;
    place-items: center;
    min-width: 1.5rem;
    min-height: 1.5rem;
    padding: 0 0.375rem;
    border: 1px solid var(--control-rule);
    border-block-end-width: 2px;
    border-radius: var(--radius-inner);
    background: var(--paper);
    font: var(--type-small);
    white-space: nowrap;
  }
</style>
