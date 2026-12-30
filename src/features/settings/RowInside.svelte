<!-- What belongs to the row above it. It lies a little deeper than the row. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  /** What it needs. */
  interface Props {
    /** Whether there are rows in it. They have their own distances. */
    hasRows: boolean;
    /** What is inside. */
    children: Snippet;
  }

  const { hasRows, children }: Props = $props();
</script>

<div class="inside">
  <div class={["content", { filled: !hasRows }]}>{@render children()}</div>
</div>

<style>
  .inside {
    padding-inline-start: var(--deeper, 0);
    border-block-start: 1px solid var(--rule);
    background: var(--paper);
  }

  /* What is inside of this starts further to the right */
  .content {
    container: sheet / inline-size;
    --deeper: var(--space-4);
  }

  .filled {
    padding: var(--space-3) var(--space-4);
  }
</style>
