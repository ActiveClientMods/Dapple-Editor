<!-- Earlier versions of the file. Each can be compared with the file, restored and deleted. -->
<script lang="ts">
  import type { FileBackend } from "../../backend/file-backend";
  import Button from "../../components/Button.svelte";
  import Notice from "../../components/Notice.svelte";
  import Sheet from "../../components/Sheet.svelte";
  import type { Splitter } from "../../settings/json-tokens";
  import { BackupList } from "../../state/backup-list.svelte";
  import type { OpenFile } from "../../state/open-file.svelte";
  import type { Saving } from "../../state/saving.svelte";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import { type Snippet, untrack } from "svelte";
  import EarlierVersionRow from "./EarlierVersionRow.svelte";

  /** What the list needs. */
  interface Props {
    /** The Rust part of the app. */
    backend: Pick<FileBackend<unknown, never, unknown>, "listBackups" | "compareWithBackup" | "deleteBackups">;
    /** The state of the file. */
    openFile: Pick<OpenFile, "readings" | "steps">;
    /** Restores a version. */
    saving: Pick<Saving, "restore" | "forgetVersion">;
    /** Other buttons that belong to the list. */
    children?: Snippet;
    /** Splits a text into pieces that differ in colour. Without it, it is a settings file. */
    split?: Splitter;
  }

  const { backend, openFile, saving, children, split }: Props = $props();
  const list = untrack(() => new BackupList(backend, openFile, saving));

  $effect(() => {
    void list.load();
  });
</script>

{#if list.failure}<Notice text={list.failure} />{/if}
{#if list.versions?.length === 0}
  <p>There is none yet. Dapple keeps the first one before it changes your file.</p>
{:else if list.versions}
  <Sheet>
    <ul>
      <!-- What was compared is old when the file changes -->
      {#each list.versions as version (`${version.id} ${openFile.readings}`)}
        <li>
          <EarlierVersionRow
            {backend}
            {saving}
            {version}
            {...split && { split }}
            ondelete={() => void list.delete(version.id)}
          />
        </li>
      {/each}
    </ul>
  </Sheet>
{/if}
<div class="actions">
  {@render children?.()}
  {#if list.versions?.length}
    <Button look="danger" icon={Trash2} onclick={() => void list.delete()}>Delete all backups</Button>
  {/if}
</div>

<style>
  li {
    padding: var(--space-2) var(--space-4);
  }

  li + li {
    border-block-start: 1px solid var(--rule);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  p {
    color: var(--text-muted);
  }
</style>
