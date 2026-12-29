<!-- The whole window: the navigation, the page, and the lower edge with what is needed on every page. -->
<script lang="ts">
  import type { Backend } from "./backend/backend";
  import FilePage from "./features/file/FilePage.svelte";
  import FilePath from "./features/file/FilePath.svelte";
  import NoFile from "./features/file/NoFile.svelte";
  import OpenLog from "./features/log/OpenLog.svelte";
  import SettingsPages from "./features/settings/SettingsPages.svelte";
  import UndoButtons from "./features/undo/UndoButtons.svelte";
  import type { Descriptions } from "./state/descriptions.svelte";
  import { Editor } from "./state/editor.svelte";
  import type { OpenFile } from "./state/open-file.svelte";

  /** What the window needs. */
  interface Props {
    /** The Rust part of the app. */
    backend: Backend;
    /** The state of the settings file. */
    openFile: OpenFile;
    /** What komorebi says about its settings. */
    descriptions: Descriptions;
  }

  const { backend, openFile, descriptions }: Props = $props();
  const editor = $derived(descriptions.settings && new Editor(openFile, descriptions.settings));
  const content = $derived(openFile.file?.content);
</script>

<div class="window">
  {#if editor && openFile.file && content?.kind === "editable"}
    <SettingsPages {editor} {openFile} file={openFile.file} {content} />
  {:else}
    <main>
      {#if openFile.file}
        <FilePage {openFile} {descriptions} file={openFile.file} />
      {:else if !openFile.isBusy}
        <NoFile {openFile} />
      {/if}
    </main>
  {/if}
  <footer>
    <FilePath {openFile} />
    {#if content?.kind === "editable"}<UndoButtons {openFile} />{/if}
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
