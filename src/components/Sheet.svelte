<!-- A sheet on the page with rows that belong together. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  /** What the sheet needs. */
  interface Props {
    /** The rows. */
    children: Snippet;
  }

  const { children }: Props = $props();
</script>

<div>{@render children()}</div>

<style>
  div {
    /* Text that is only for screen readers stays inside, so it can't make the page scroll */
    position: relative;
    overflow: hidden;
    border: 1px solid var(--rule);
    border-radius: var(--radius);
    background: var(--sheet);
    container: sheet / inline-size;
  }
</style>
