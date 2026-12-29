<!--
  The text of the settings file with the numbers of its lines. One line can be marked. The browser
  makes what scrolls reachable with the keyboard.
-->
<script lang="ts">
  /** What it shows. */
  interface Props {
    /** The text. */
    text: string;
    /** The line to mark and to scroll to, counted from 1. */
    marked?: number | null;
  }

  const { text, marked }: Props = $props();
  const lines = $derived(text.split(/\r?\n/));
  const numbers = $derived(lines.map((_, index) => index + 1).join("\n"));
  const at = $derived(marked ? marked - 1 : lines.length);
  const before = $derived(lines.slice(0, at).map((line) => `${line}\n`));
  const after = $derived(lines.slice(at + 1));

  /**
   * Scrolls to the marked line.
   *
   * @param line - The marked line.
   */
  function show(line: HTMLElement): void {
    line.scrollIntoView({ block: "center" });
  }
</script>

<div class="file" role="region" aria-label="Text of the settings file">
  <pre class="numbers" aria-hidden="true">{numbers}</pre>
  <pre class="text">{before.join("")}{#if marked}<mark {@attach show}>{`${lines[at] ?? ""}\n`}</mark>{/if}{after.join(
      "\n",
    )}</pre>
</div>

<style>
  .file {
    display: grid;
    grid-template-columns: max-content minmax(max-content, 1fr);
    /* Something above it can be long. Then the page scrolls too */
    min-height: 12rem;
    overflow: auto;
    border-block: 1px solid var(--rule);
  }

  pre {
    margin: 0;
    padding-block: var(--space-3);
    font: var(--type-file);
    tab-size: 4;
  }

  .numbers {
    position: sticky;
    left: 0;
    padding-inline: 0 var(--space-4);
    background: var(--paper);
    color: var(--text-muted);
    text-align: end;
  }

  .text {
    overflow: visible;
    user-select: text;
  }

  mark {
    display: block;
    background: var(--selected);
    color: inherit;
  }
</style>
