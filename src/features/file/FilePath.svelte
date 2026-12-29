<!-- The path of the open file, a button to choose another one, and why the last step failed. -->
<script lang="ts">
  import Button from "../../components/Button.svelte";
  import Notice from "../../components/Notice.svelte";
  import type { OpenFile } from "../../state/open-file.svelte";

  /** What it needs. */
  interface Props {
    /** The state of the settings file. */
    openFile: OpenFile;
  }

  const { openFile }: Props = $props();
</script>

{#if openFile.file}
  <div class="path">
    {#if openFile.failure}<Notice text={openFile.failure} />{/if}
    <span class="file">{openFile.file.path}</span>
  </div>
  <Button onclick={() => void openFile.choose()}>Choose another file</Button>
{/if}

<style>
  .path {
    display: grid;
    flex: 1 1 12rem;
    gap: var(--space-1);
    min-width: 0;
  }

  .file {
    color: var(--text-muted);
    font: var(--type-file);
    overflow-wrap: anywhere;
    user-select: text;
  }
</style>
