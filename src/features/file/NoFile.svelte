<!-- The page while no settings file is open. -->
<script lang="ts">
  import type { Backend } from "../../backend/backend";
  import Button from "../../components/Button.svelte";
  import Notice from "../../components/Notice.svelte";
  import PageHeading from "../../components/PageHeading.svelte";
  import type { OpenFile } from "../../state/open-file.svelte";
  import OpenLog from "../log/OpenLog.svelte";

  /** What it needs. */
  interface Props {
    /** The Rust part of the app. */
    backend: Pick<Backend, "openLog">;
    /** The state of the settings file. */
    openFile: OpenFile;
  }

  const { backend, openFile }: Props = $props();
</script>

<section>
  {#if openFile.steps.failure}
    <PageHeading
      title="No settings file is open"
      summary="Dapple edits the file komorebi.json, and it needs one first."
    />
    <Notice text={openFile.steps.failure} />
  {:else}
    <PageHeading
      title="komorebi has no settings file yet"
      summary="Run “komorebic quickstart” in a terminal to create one. If yours has another place, choose it."
    />
  {/if}
  <div class="actions">
    <Button look="primary" onclick={() => void openFile.choose()}>Choose a file</Button>
    <Button onclick={() => void openFile.find()}>Look again</Button>
    <OpenLog openLog={() => backend.openLog()} />
  </div>
</section>

<style>
  section {
    display: grid;
    gap: var(--space-6);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
