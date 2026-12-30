<!-- The whole window: the navigation, the page, and the lower edge with what is needed on every page. -->
<script lang="ts">
  import { untrack } from "svelte";
  import type { Backend } from "./backend/backend";
  import type { Review } from "./backend/generated/Review";
  import FilePage from "./features/file/FilePage.svelte";
  import FilePath from "./features/file/FilePath.svelte";
  import MistakeNotice from "./features/log/MistakeNotice.svelte";
  import { logBrokenPage } from "./log/logging";
  import NoFile from "./features/file/NoFile.svelte";
  import ChangedValues from "./features/saving/ChangedValues.svelte";
  import DiskNotice from "./features/saving/DiskNotice.svelte";
  import SaveButtons from "./features/saving/SaveButtons.svelte";
  import SettingsPages from "./features/settings/SettingsPages.svelte";
  import UndoButtons from "./features/undo/UndoButtons.svelte";
  import type { ConnectedMonitors } from "./state/connected-monitors.svelte";
  import type { Descriptions } from "./state/descriptions.svelte";
  import { Editor } from "./state/editor.svelte";
  import type { SettingChange } from "./backend/generated/SettingChange";
  import { FILE, HOTKEY_REVIEW, HOTKEYS, REVIEW } from "./settings/pages";
  import type { Hotkeys } from "./state/hotkeys.svelte";
  import type { LiveChanges } from "./state/live-changes.svelte";
  import type { Mistakes } from "./state/mistakes.svelte";
  import type { OpenFile } from "./state/open-file.svelte";
  import { setPreferences } from "./features/preferences/preferences";
  import type { PreferenceState } from "./state/preferences.svelte";
  import type { Place } from "./state/place.svelte";
  import type { AboutFile } from "./state/about-file.svelte";
  import type { Saving } from "./state/saving.svelte";

  /** What the window needs. */
  interface Props {
    /** The Rust part of the app. */
    backend: Backend;
    /** The state of the settings file. */
    openFile: OpenFile;
    /** What komorebi says about its settings. */
    descriptions: Descriptions;
    /** Saves the file and compares it with the disk. */
    saving: Saving;
    /** Knows what saving would do. */
    preview: AboutFile<Review>;
    /** The script with the hotkeys. */
    hotkeys: Hotkeys;
    /** What is connected to this computer. */
    monitors: ConnectedMonitors;
    /** Lets komorebi show changes before they are saved. */
    live: LiveChanges;
    /** The page that is shown. */
    place: Place;
    /** What the user chose for Dapple itself. */
    preferences: PreferenceState;
    /** Mistakes of the window itself. */
    mistakes: Mistakes;
  }

  const {
    backend,
    openFile,
    descriptions,
    saving,
    preview,
    hotkeys,
    monitors,
    live,
    place,
    preferences,
    mistakes,
  }: Props = $props();
  const editor = $derived(descriptions.settings && new Editor(openFile, descriptions.settings));
  const content = $derived(openFile.file?.content);

  /** Whether the lower edge is about the script with the hotkeys. */
  const isAboutScript = $derived(
    content?.kind === "editable" && (place.page === HOTKEYS || place.page === HOTKEY_REVIEW),
  );

  /** Shows the window again after it broke. */
  let tryAgain = $state.raw<() => void>(() => undefined);

  setPreferences(untrack(() => preferences));

  $effect.pre(() => {
    document.documentElement.dataset["theme"] = preferences.chosen.theme;
  });

  $effect(() => {
    // Each change of the file or the preferences makes a new object, and a new file can need a way back
    const now = { file: openFile.file, preferences: preferences.chosen };
    if (now.file) void untrack(() => live.show());
  });
</script>

<!-- The user comes back, maybe from a text editor -->
<svelte:window
  onfocus={() => {
    void saving.look();
    void hotkeys.saving.look();
  }}
/>

<svelte:boundary
  onerror={(error: unknown, reset: () => void) => {
    logBrokenPage(error);
    tryAgain = reset;
  }}
>
  <div class="window">
    {#if editor && openFile.file && content?.kind === "editable"}
      <SettingsPages
        {backend}
        {place}
        {preview}
        {editor}
        {openFile}
        {saving}
        {hotkeys}
        {monitors}
        file={openFile.file}
        {content}
      />
    {:else}
      <main>
        {#if openFile.file}
          <FilePage {backend} {openFile} {saving} {descriptions} file={openFile.file} />
        {:else if !openFile.steps.isBusy}
          <NoFile {backend} {openFile} />
        {/if}
      </main>
    {/if}
    <!-- Below the page, so that nothing jumps when someone comes back and clicks -->
    <div>
      {#if mistakes.isOpen}
        <MistakeNotice
          openLog={() => backend.openLog()}
          text="What you did last may not have worked. If something looks wrong, save and start Dapple again."
          action="Close"
          onaction={() => {
            mistakes.putAway();
          }}
        />
      {/if}
      <DiskNotice {saving} name="settings file" page={FILE}>
        {#snippet change(lost: SettingChange)}<ChangedValues change={lost} />{/snippet}
      </DiskNotice>
      <DiskNotice saving={hotkeys.saving} name="script" page={HOTKEYS}>
        {#snippet change(keys: string)}{keys}{/snippet}
      </DiskNotice>
    </div>
    {#if isAboutScript}
      {#if hotkeys.script.file}
        <footer>
          <FilePath openFile={hotkeys.script} saving={hotkeys.saving} />
          {#if hotkeys.script.file.content.kind === "editable"}
            <UndoButtons openFile={hotkeys.script} />
            <SaveButtons openFile={hotkeys.script} saving={hotkeys.saving} {place} review={HOTKEY_REVIEW} />
          {/if}
        </footer>
      {/if}
    {:else if openFile.file}
      <footer>
        <FilePath {openFile} {saving} {live} />
        {#if content?.kind === "editable"}
          <UndoButtons {openFile} />
          <SaveButtons {openFile} {saving} {place} review={REVIEW} />
        {/if}
      </footer>
    {/if}
  </div>
  {#snippet failed()}
    <MistakeNotice
      openLog={() => backend.openLog()}
      text="It can't show the window. Your changes are still there. Try it again, or start Dapple again without them."
      action="Try again"
      onaction={tryAgain}
    />
  {/snippet}
</svelte:boundary>

<style>
  .window {
    display: grid;
    grid-template-rows: minmax(0, 1fr) auto auto;
    height: 100vh;
  }

  main {
    overflow: auto;
    scrollbar-gutter: stable;
    padding: var(--space-8);
    /* The place of the scrollbar is a part of it */
    padding-inline-end: calc(var(--space-8) - var(--scrollbar));
  }

  footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2) var(--space-4);
    padding: var(--space-2) var(--space-3);
    border-top: 1px solid var(--rule);
    background: var(--side);
  }
</style>
