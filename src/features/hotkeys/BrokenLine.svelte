<!-- One line that whkd can't read, or several that belong together: why, and a field to correct it. -->
<script lang="ts">
  import X from "@lucide/svelte/icons/x";
  import type { BrokenView } from "../../backend/generated/BrokenView";
  import Button from "../../components/Button.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import type { Hotkeys } from "../../state/hotkeys.svelte";
  import CodeField from "./CodeField.svelte";

  /** What the row needs. */
  interface Props {
    /** Changes the file. */
    hotkeys: Hotkeys;
    /** The line. */
    part: BrokenView;
  }

  const { hotkeys, part }: Props = $props();
  const { script } = $derived(hotkeys);
  const name = $derived(`Line ${String(part.line)}`);

  /** Why the last text isn't possible either. */
  let refused = $state<string>();

  /**
   * Replaces the line.
   *
   * @param text - The new text. Without one, the line is removed.
   */
  async function correct(text: string): Promise<void> {
    refused = await script.tryEdit(() => ({ kind: "correct", broken: part.name, text }));
  }
</script>

<div class="row">
  <div class="about">
    <p><strong>{name}</strong> {part.message}</p>
    <CodeField
      name={`${name} of the file`}
      text={part.name.text}
      example=""
      least={1}
      problem={refused}
      onchange={(text: string) => void correct(text)}
    />
    {#if part.suggestion !== null}
      {@render fix(part.suggestion)}
    {/if}
  </div>
  <IconButton icon={X} label={`Remove line ${String(part.line)}`} onclick={() => void correct("")} />
</div>

{#snippet fix(suggestion: string)}
  <div>
    <Button onclick={() => void correct(suggestion)}>
      {suggestion === part.name.text ? "Move it up" : "Correct it"}
    </Button>
  </div>
{/snippet}

<style>
  .row {
    display: flex;
    align-items: start;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-2) var(--space-3) var(--space-4);
  }

  .about {
    display: grid;
    flex: 1 1 auto;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
    min-width: 0;
  }

  p {
    max-width: var(--line-length);
    overflow-wrap: anywhere;
  }
</style>
