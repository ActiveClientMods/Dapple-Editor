<!-- The lines of a file that whkd can't read. Each can be corrected or removed here. -->
<script lang="ts">
  import type { BrokenView } from "../../backend/generated/BrokenView";
  import Sheet from "../../components/Sheet.svelte";
  import type { Hotkeys } from "../../state/hotkeys.svelte";
  import BrokenLine from "./BrokenLine.svelte";

  /** What it needs. */
  interface Props {
    /** Changes the file. */
    hotkeys: Hotkeys;
    /** The lines, in the order of the file. */
    broken: readonly BrokenView[];
  }

  const { hotkeys, broken }: Props = $props();
</script>

<div class="group">
  <header>
    <h2>Lines that whkd can't read</h2>
    <p>
      Because of them, whkd doesn't start, or it ignores all hotkeys below them. Correct them here, or remove them if
      nobody needs them.
    </p>
  </header>
  <Sheet>
    <ul>
      {#each broken as part (part.name.text + String(part.name.first))}
        <li><BrokenLine {hotkeys} {part} /></li>
      {/each}
    </ul>
  </Sheet>
</div>

<style>
  .group {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
  }

  h2 {
    font: var(--type-heading);
  }

  p {
    max-width: var(--line-length);
    color: var(--text-muted);
  }

  li + li {
    border-block-start: 1px solid var(--rule);
  }
</style>
