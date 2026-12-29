<!-- The whole window: the page, and the lower edge with what is needed on every page. -->
<script lang="ts">
  import type { Backend } from "./backend/backend";
  import FilePage from "./features/file/FilePage.svelte";
  import FilePath from "./features/file/FilePath.svelte";
  import NoFile from "./features/file/NoFile.svelte";
  import OpenLog from "./features/log/OpenLog.svelte";
  import type { OpenFile } from "./state/open-file.svelte";

  /** What the window needs. */
  interface Props {
    /** The Rust part of the app. */
    backend: Backend;
    /** The state of the settings file. */
    openFile: OpenFile;
  }

  const { backend, openFile }: Props = $props();
</script>

<div class="window">
  <main>
    {#if openFile.file}
      <FilePage {openFile} file={openFile.file} />
    {:else if !openFile.isBusy}
      <NoFile {openFile} />
    {/if}
  </main>
  <footer>
    <FilePath {openFile} />
    <OpenLog openLog={() => backend.openLog()} />
  </footer>
</div>

<style>
  .window {
    display: grid;
    grid-template-rows: minmax(0, 1fr) auto;
    height: 100vh;
  }

  main {
    overflow: auto;
    padding: var(--space-8);
  }

  footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2) var(--space-4);
    padding: var(--space-2) var(--space-4);
    border-top: 1px solid var(--rule);
    background: var(--side);
  }
</style>
