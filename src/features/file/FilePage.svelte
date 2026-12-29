<!-- The page with the text of the settings file. If the file has a mistake, it leads to it. -->
<script lang="ts">
  import type { SettingsFile } from "../../backend/generated/SettingsFile";
  import Button from "../../components/Button.svelte";
  import Notice from "../../components/Notice.svelte";
  import PageHeading from "../../components/PageHeading.svelte";
  import type { OpenFile } from "../../state/open-file.svelte";
  import FileText from "./FileText.svelte";

  /** What it needs. */
  interface Props {
    /** The state of the settings file. */
    openFile: OpenFile;
    /** The file that is open. */
    file: SettingsFile;
  }

  const { openFile, file }: Props = $props();
</script>

<section>
  {#if file.mistake}
    <PageHeading title="The settings file has a mistake" summary="Dapple can edit it as soon as it is corrected." />
    <Notice text={file.mistake.message} />
  {:else}
    <PageHeading title="Settings file" summary="This is what komorebi reads. Dapple changes only what you edit." />
  {/if}
  <div class="actions">
    <Button look={file.mistake ? "primary" : "plain"} onclick={() => void openFile.openInEditor()}>
      Open in editor
    </Button>
    <Button onclick={() => void openFile.readAgain()}>Read again</Button>
  </div>
  <FileText text={file.text} marked={file.mistake?.line} />
</section>

<style>
  section {
    display: grid;
    grid-template-rows: auto auto auto;
    align-content: start;
    gap: var(--space-6);
    height: 100%;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
