<!-- The page with the text of the settings file. If the file has a mistake, it leads to it. -->
<script lang="ts">
  import type { Backend } from "../../backend/backend";
  import type { SettingsFile } from "../../backend/generated/SettingsFile";
  import Button from "../../components/Button.svelte";
  import Fold from "../../components/Fold.svelte";
  import Notice from "../../components/Notice.svelte";
  import PageHeading from "../../components/PageHeading.svelte";
  import type { Descriptions } from "../../state/descriptions.svelte";
  import type { OpenFile } from "../../state/open-file.svelte";
  import type { Saving } from "../../state/saving.svelte";
  import Backups from "../backups/Backups.svelte";
  import OpenLog from "../log/OpenLog.svelte";
  import FileText from "./FileText.svelte";

  /** What it needs. */
  interface Props {
    /** The Rust part of the app. */
    backend: Pick<Backend, "openLog" | "listBackups" | "compareWithBackup" | "deleteBackups">;
    /** The state of the settings file. */
    openFile: OpenFile;
    /** Restores an earlier version. */
    saving: Saving;
    /** The file that is open. */
    file: SettingsFile;
    /** What komorebi says about its settings, if the other pages need it and don't have it. */
    descriptions?: Descriptions;
  }

  const { backend, openFile, saving, file, descriptions }: Props = $props();
  const mistake = $derived(file.content.kind === "broken" ? file.content : undefined);
</script>

<section>
  {#if mistake}
    <PageHeading title="The settings file has a mistake" summary="Dapple can edit it as soon as it is corrected." />
    <Notice text={mistake.message} />
  {:else}
    <PageHeading
      title="Settings file"
      summary="The text of your file with all changes. Dapple touches only what you edit."
    />
    {#if descriptions?.failure}
      <Notice text={descriptions.failure} />
      <div><Button look="primary" onclick={() => void descriptions.load()}>Try again</Button></div>
    {/if}
  {/if}
  <div class="actions">
    <Button look={mistake ? "primary" : "plain"} onclick={() => void openFile.openInEditor()}>Open in editor</Button>
    <Button onclick={() => void openFile.readAgain()}>Read again</Button>
    <Button onclick={() => void openFile.choose()}>Choose another file</Button>
    <OpenLog openLog={() => backend.openLog()} />
  </div>
  {#if mistake}
    <div class="backups">
      <Fold>
        {#snippet title()}Restore an earlier version{/snippet}
        <Backups {backend} {openFile} {saving} />
      </Fold>
    </div>
  {/if}
  <FileText text={file.text} marked={mistake?.line} />
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    height: 100%;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
