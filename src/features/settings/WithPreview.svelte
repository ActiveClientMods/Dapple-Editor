<!-- Settings with a preview next to them. It stays in view while they scroll by. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  /** What it needs. */
  interface Props {
    /** The preview. */
    preview: Snippet;
    /** The settings. */
    children: Snippet;
  }

  const { preview, children }: Props = $props();
</script>

<div class="both">
  <div class="preview">{@render preview()}</div>
  <div class="settings">{@render children()}</div>
</div>

<style>
  .both {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 24rem;
    align-items: start;
    gap: var(--space-4) var(--space-8);
  }

  .preview {
    position: sticky;
    grid-area: 1 / 2;
    inset-block-start: 0;
  }

  .settings {
    display: grid;
    justify-items: start;
    gap: var(--space-2);
    container: page / inline-size;
  }

  .settings > :global(ul) {
    justify-self: stretch;
  }

  @container page (width < 46rem) {
    .both {
      grid-template-columns: minmax(0, 1fr);
    }

    .preview {
      position: static;
      grid-area: auto;
    }
  }
</style>
