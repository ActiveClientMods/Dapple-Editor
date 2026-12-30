<!-- The lines of the script that saving would change. -->
<script lang="ts">
  import { untrack } from "svelte";
  import LineComparison from "../../components/LineComparison.svelte";
  import Notice from "../../components/Notice.svelte";
  import PageHeading from "../../components/PageHeading.svelte";
  import Sheet from "../../components/Sheet.svelte";
  import { toScriptTokens } from "../../hotkeys/script-tokens";
  import { HOTKEY_REVIEW } from "../../settings/pages";
  import { AboutFile } from "../../state/about-file.svelte";
  import type { Hotkeys } from "../../state/hotkeys.svelte";

  /** What the page needs. */
  interface Props {
    /** The script and its changes. */
    hotkeys: Hotkeys;
  }

  const { hotkeys }: Props = $props();
  const preview = untrack(() => new AboutFile(hotkeys.script, () => hotkeys.backend.reviewHotkeys()));

  $effect(() => {
    void preview.load();
  });
</script>

<section>
  <PageHeading
    title={HOTKEY_REVIEW}
    summary="What saving would change in your script. All other lines stay as they are."
  />
  {#if preview.failure}<Notice text={preview.failure} />{/if}
  {#if hotkeys.script.changes.length === 0}
    <p>No change waits to be saved.</p>
  {:else if preview.answer}
    <Sheet><LineComparison parts={preview.answer} split={toScriptTokens} /></Sheet>
  {/if}
</section>

<style>
  section {
    display: grid;
    align-content: start;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-6);
    max-width: var(--page);
    margin-inline: auto;
  }

  p {
    color: var(--text-muted);
  }
</style>
