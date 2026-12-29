<!-- Earlier versions of the file. Each can be compared with the file and restored. -->
<script lang="ts">
  import type { Backend } from "../../backend/backend";
  import Notice from "../../components/Notice.svelte";
  import { BackupList } from "../../state/backup-list.svelte";
  import type { OpenFile } from "../../state/open-file.svelte";
  import type { Saving } from "../../state/saving.svelte";
  import { untrack } from "svelte";
  import EarlierVersionRow from "./EarlierVersionRow.svelte";

  /** What the list needs. */
  interface Props {
    /** The Rust part of the app. */
    backend: Pick<Backend, "listBackups" | "compareWithBackup">;
    /** The state of the settings file. */
    openFile: OpenFile;
    /** Restores a version. */
    saving: Saving;
  }

  const { backend, openFile, saving }: Props = $props();
  const list = untrack(() => new BackupList(backend, openFile));

  $effect(() => {
    void list.load();
  });
</script>

{#if list.failure}<Notice text={list.failure} />{/if}
{#if list.versions?.length === 0}
  <p>There is none yet. Dapple keeps the first one before it changes your file.</p>
{:else if list.versions}
  <ul>
    <!-- What was compared is old when the file changes -->
    {#each list.versions as version (`${version.id} ${openFile.readings}`)}
      <li><EarlierVersionRow {backend} {saving} {version} /></li>
    {/each}
  </ul>
{/if}

<style>
  li {
    padding-block: var(--space-3);
    border-block-start: 1px solid var(--rule);
  }

  p {
    color: var(--text-muted);
  }
</style>
