<!--
  The text of a file in colours, with the numbers of its lines. Lines can be marked. The
  browser makes what scrolls reachable with the keyboard.
-->
<script lang="ts">
  import { tick } from "svelte";
  import Code from "../../components/Code.svelte";
  import { type Splitter, toLines } from "../../settings/json-tokens";

  /** What it shows. */
  interface Props {
    /** The text. */
    text: string;
    /** What it is, for screen readers. */
    label?: string;
    /** Splits it into pieces that differ in colour. Without it, it is a settings file. */
    split?: Splitter;
    /** The numbers of lines to mark, counted from 1. A `problem` stops something, with a `warning` it goes on. */
    marks?: ReadonlyMap<number, "problem" | "warning">;
    /** The line to scroll to, counted from 1. Asking for the same line again needs a new object. */
    target?: { readonly line: number } | undefined;
  }

  const { text, label = "Text of the settings file", split, marks = new Map(), target }: Props = $props();
  const lines = $derived(toLines(text, split).map((tokens, index) => ({ tokens, kind: marks.get(index + 1) })));
  let shown: HTMLElement | undefined;

  $effect(() => {
    if (!target) return;
    const { line } = target;
    void tick().then(() => {
      shown?.querySelector(`[data-line="${line}"]`)?.scrollIntoView({ block: "center" });
    });
  });
</script>

<div class="file" role="region" aria-label={label} bind:this={shown}>
  <div class="lines">
    {#each lines as { tokens, kind }, index (index)}
      <div class={["line", kind]} data-line={index + 1}>
        <span class="number" aria-hidden="true">{index + 1}</span>
        <pre>{#if kind}<mark><Code {tokens} /></mark>{:else}<Code {tokens} />{/if}</pre>
      </div>
    {/each}
  </div>
</div>

<style>
  .file {
    /* Something above it can be long. Then the page scrolls too */
    min-height: 12rem;
    overflow: auto;
    border: 1px solid var(--rule);
    border-radius: var(--radius);
    background: var(--sheet);
    font: var(--type-file);
  }

  .lines {
    width: max-content;
    min-width: 100%;
    padding-block: var(--space-2);
  }

  .line {
    display: grid;
    grid-template-columns: 5ch max-content;
    gap: var(--space-4);
    border-inline-start: 3px solid transparent;
  }

  .number {
    position: sticky;
    left: 0;
    background: var(--sheet);
    color: var(--text-muted);
    text-align: end;
    user-select: none;
  }

  pre {
    /* Also for an empty line */
    min-height: 1lh;
    margin: 0;
    padding-inline-end: var(--space-4);
    font: inherit;
    tab-size: 4;
    user-select: text;
  }

  .problem,
  .problem .number,
  .warning,
  .warning .number {
    background: var(--hover);
  }

  .problem {
    border-color: var(--danger);
  }

  .warning {
    border-color: var(--warning);
  }

  mark {
    background: none;
    color: inherit;
  }
</style>
