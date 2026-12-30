<!-- A piece of a settings file in colours. It only adds elements around the pieces, so the text stays the same. -->
<script lang="ts">
  import type { Token } from "../settings/json-tokens";

  /** What it shows. */
  interface Props {
    /** The pieces. */
    tokens: readonly Token[];
  }

  const { tokens }: Props = $props();
</script>

{#each tokens as { kind, text }, index (index)}{#if kind === "other"}{text}{:else}<span class={kind}>
      {text}
    </span>{/if}{/each}

<style>
  .name {
    color: var(--code-name);
  }

  .text {
    color: var(--code-text);
  }

  .number {
    color: var(--code-number);
  }

  .word {
    color: var(--code-word);
  }

  .comment,
  .sign {
    color: var(--text-muted);
  }

  .comment {
    font-style: italic;
  }
</style>
