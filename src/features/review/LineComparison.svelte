<!-- The lines of the file that change, with a few lines around them. -->
<script lang="ts">
  import type { ComparedLine } from "../../backend/generated/ComparedLine";
  import type { LineKind } from "../../backend/generated/LineKind";

  /** What it shows. */
  interface Props {
    /** The lines, in parts that belong together. */
    parts: readonly (readonly ComparedLine[])[];
  }

  /** The sign in front of a line, and what screen readers say instead. */
  const SIGNS: Readonly<Record<LineKind, { sign: string; word: string }>> = {
    same: { sign: " ", word: "" },
    removed: { sign: "−", word: "Removed:" },
    added: { sign: "+", word: "Added:" },
  };

  const { parts }: Props = $props();
</script>

{#if parts.length > 0}
  <div>
    <h2>Lines in the file</h2>
    <div class="lines" role="region" aria-label="Lines that change">
      {#each parts as part, position (position)}
        <div class="part">
          {#each part as { kind, number, text } (`${kind}${number}`)}
            <div class={kind}>
              <span class="number" aria-hidden="true">{number}</span>
              <span aria-hidden="true">{SIGNS[kind].sign}</span>
              <span class="text">
                {#if SIGNS[kind].word}<span class="unseen">{SIGNS[kind].word}</span>{/if}{text}
              </span>
            </div>
          {/each}
        </div>
      {/each}
    </div>
  </div>
{/if}

<style>
  h2 {
    margin-block-end: var(--space-2);
    font: var(--type-heading);
  }

  .lines {
    /* Text that is only for screen readers stays inside, so it can't make the window scroll */
    position: relative;
    overflow-x: auto;
    border-block: 1px solid var(--rule);
    font: var(--type-file);
    tab-size: 4;
    user-select: text;
    white-space: pre;
  }

  .part {
    width: max-content;
    min-width: 100%;
    padding-block: var(--space-2);
  }

  .part + .part {
    border-block-start: 1px solid var(--rule);
  }

  .part > div {
    display: grid;
    grid-template-columns: 4ch 1ch max-content;
    gap: var(--space-2);
  }

  .number {
    color: var(--text-muted);
    text-align: end;
    user-select: none;
  }

  .removed {
    color: var(--text-muted);
  }

  .removed .text {
    text-decoration: line-through;
  }

  .added {
    background: var(--selected);
  }
</style>
