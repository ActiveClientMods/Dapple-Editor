<!-- The path of the open file, what just happened to it, and why the last step failed. -->
<script lang="ts">
  import Button from "../../components/Button.svelte";
  import Notice from "../../components/Notice.svelte";
  import type { LiveChanges } from "../../state/live-changes.svelte";
  import type { OpenFile } from "../../state/open-file.svelte";
  import type { Saving } from "../../state/saving.svelte";

  /** What it needs. */
  interface Props {
    /** The state of the file. */
    openFile: {
      readonly file?: { readonly path: string } | undefined;
      readonly steps: Pick<OpenFile["steps"], "failure">;
    };
    /** Knows what just happened. */
    saving: Pick<Saving, "messages" | "canTakeBack" | "takeBack">;
    /** Knows whether komorebi shows the changes. Only needed for a file where it can. */
    live?: LiveChanges;
  }

  const { openFile, saving, live }: Props = $props();
</script>

{#if openFile.file}
  <div class="path">
    {#if openFile.steps.failure}<Notice text={openFile.steps.failure} />{/if}
    {#if live?.failure}<Notice text={live.failure} />{/if}
    <!-- It is always there, as screen readers only read what appears in something they already know -->
    <div role="status">
      <!-- After a failure, the last success would only confuse -->
      {#if !openFile.steps.failure}
        {#each saving.messages as message (message)}<p>{message}</p>{/each}
      {/if}
    </div>
    <span class="file">{openFile.file.path}</span>
  </div>
  {#if saving.canTakeBack}
    <Button onclick={() => void saving.takeBack()}>Bring the old version back</Button>
  {/if}
{/if}

<style>
  .path {
    display: grid;
    flex: 1 1 14rem;
    align-content: center;
    min-width: 0;
    /* A message fits above the path without making the lower edge higher */
    min-height: 2.5rem;
  }

  .file {
    color: var(--text-muted);
    font: var(--type-file);
    overflow-wrap: anywhere;
    user-select: text;
  }
</style>
