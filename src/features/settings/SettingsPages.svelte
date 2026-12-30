<!-- The navigation and the page that is chosen in it. -->
<script lang="ts">
  import { untrack } from "svelte";
  import type { Backend } from "../../backend/backend";
  import type { Content } from "../../backend/generated/Content";
  import type { Review } from "../../backend/generated/Review";
  import type { SettingsFile } from "../../backend/generated/SettingsFile";
  import {
    ANIMATIONS,
    BACKUPS,
    FILE,
    HOTKEY_REVIEW,
    HOTKEYS,
    MONITORS,
    MORE,
    otherSettings,
    PAGE_GROUPS,
    PREFERENCES,
    PROFILES,
    REVIEW,
    settingsOf,
  } from "../../settings/pages";
  import type { Focus } from "../../settings/look";
  import { listSettings, search } from "../../settings/search";
  import { isObject } from "../../settings/values";
  import { OpenWindows } from "../../state/open-windows.svelte";
  import type { ConnectedMonitors } from "../../state/connected-monitors.svelte";
  import type { Hotkeys } from "../../state/hotkeys.svelte";
  import type { Editor } from "../../state/editor.svelte";
  import type { OpenFile } from "../../state/open-file.svelte";
  import type { Place } from "../../state/place.svelte";
  import type { AboutFile } from "../../state/about-file.svelte";
  import type { Saving } from "../../state/saving.svelte";
  import AnimationsPage from "../animations/AnimationsPage.svelte";
  import BackupsPage from "../backups/BackupsPage.svelte";
  import FilePage from "../file/FilePage.svelte";
  import HotkeyReviewPage from "../hotkeys/HotkeyReviewPage.svelte";
  import HotkeysPage from "../hotkeys/HotkeysPage.svelte";
  import { setWindows } from "../rules/windows";
  import LookPage from "../look/LookPage.svelte";
  import MonitorsPage from "../monitors/MonitorsPage.svelte";
  import { iconOf } from "../navigation/icons";
  import Navigation from "../navigation/Navigation.svelte";
  import PreferencesPage from "../preferences/PreferencesPage.svelte";
  import ProfilesPage from "../profiles/ProfilesPage.svelte";
  import ReviewPage from "../review/ReviewPage.svelte";
  import SearchField from "../search/SearchField.svelte";
  import SearchResults from "../search/SearchResults.svelte";
  import SettingsPage from "./SettingsPage.svelte";

  /** What the pages need. */
  interface Props {
    /** The Rust part of the app. */
    backend: Backend;
    /** The page that is shown. */
    place: Place;
    /** Knows what saving would do. */
    preview: AboutFile<Review>;
    /** Changes the settings. */
    editor: Editor;
    /** The state of the settings file. */
    openFile: OpenFile;
    /** Saves the file and restores earlier versions. */
    saving: Saving;
    /** The script with the hotkeys. */
    hotkeys: Hotkeys;
    /** What is connected to this computer. */
    monitors: ConnectedMonitors;
    /** The file that is open. */
    file: SettingsFile;
    /** Its settings. */
    content: Extract<Content, { kind: "editable" }>;
  }

  const { backend, place, preview, editor, openFile, saving, hotkeys, monitors, file, content }: Props = $props();

  setWindows(new OpenWindows(untrack(() => backend)));

  /** What has the focus in the preview of a page. Pages without one have none. */
  const STARTS: Readonly<Record<string, Focus>> = {
    Borders: "single",
    Stackbar: "stack",
    Transparency: "single",
    Theme: "stack",
  };

  const pages = PAGE_GROUPS.flatMap((group) => group.pages);
  const page = $derived(pages.find(({ title }) => title === place.page));
  const start = $derived(STARTS[place.page]);
  const others = $derived(
    otherSettings(editor.settings, isObject(content.current) ? Object.keys(content.current) : []),
  );
  /** For each changed setting, the name of the outermost one that it belongs to. */
  const changed = $derived(content.changes.map(({ path }) => path[0]));
  const placed = new Set<unknown>(pages.flatMap(({ names }) => names));

  const isSearching = $derived(place.query.trim() !== "");
  const findable = $derived(isSearching ? listSettings(editor.settings, content.current) : []);
  const results = $derived(search(findable, place.query));
  let shownResults = $state<HTMLElement>();

  const [desktop, ...otherGroups] = $derived(
    PAGE_GROUPS.map((group) => ({
      title: group.title,
      entries: group.pages.map(({ title, names }) => ({
        title,
        icon: iconOf(title),
        changes: changed.filter((name) => names.some((one) => one === name)).length,
      })),
    })),
  );
  const keys = $derived({ title: HOTKEYS, icon: iconOf(HOTKEYS), changes: hotkeys.script.changes.length });
  const groups = $derived([
    { title: desktop?.title ?? "", entries: [...(desktop?.entries ?? []), keys] },
    ...otherGroups,
    {
      title: "Other",
      entries: [
        { title: MORE, icon: iconOf(MORE), changes: changed.filter((name) => !placed.has(name)).length },
        { title: PROFILES, icon: iconOf(PROFILES), changes: 0 },
        { title: BACKUPS, icon: iconOf(BACKUPS), changes: 0 },
        { title: FILE, icon: iconOf(FILE), changes: 0 },
      ],
    },
    { title: "Dapple", entries: [{ title: PREFERENCES, icon: iconOf(PREFERENCES), changes: 0 }] },
  ]);
</script>

<div class="pages">
  <div class="side">
    <div class="search">
      <SearchField
        {place}
        onenter={() => {
          if (results[0]) place.show(results[0].path);
        }}
        ondown={() => {
          shownResults?.querySelector("button")?.focus();
        }}
      />
    </div>
    <Navigation
      {groups}
      current={isSearching ? "" : place.page}
      onselect={(title: string) => {
        place.open(title);
      }}
    />
  </div>
  {#if isSearching}<main bind:this={shownResults}><SearchResults {results} {place} /></main>{/if}
  {#key place.visit}
    <!-- While the results are shown, it keeps what is open on it and how far it was scrolled -->
    <main hidden={isSearching}>
      {#if page?.title === MONITORS}
        <MonitorsPage
          {...page}
          {editor}
          {monitors}
          settings={settingsOf(page, editor.settings)}
          target={place.target}
        />
      {:else if page?.title === ANIMATIONS}
        <AnimationsPage {...page} {editor} settings={settingsOf(page, editor.settings)} target={place.target} />
      {:else if page && start}
        <LookPage {...page} {editor} settings={settingsOf(page, editor.settings)} target={place.target} {start} />
      {:else if page}
        <SettingsPage {...page} {editor} settings={settingsOf(page, editor.settings)} target={place.target} />
      {:else if place.page === MORE}
        <SettingsPage
          title={MORE}
          summary="Settings that have no place on another page."
          {editor}
          {...others}
          target={place.target}
        />
      {:else if place.page === REVIEW}
        <ReviewPage {editor} {openFile} {preview} {place} />
      {:else if place.page === HOTKEYS}
        <HotkeysPage {hotkeys} />
      {:else if place.page === HOTKEY_REVIEW}
        <HotkeyReviewPage {hotkeys} />
      {:else if place.page === PROFILES}
        <ProfilesPage {backend} {openFile} {saving} />
      {:else if place.page === BACKUPS}
        <BackupsPage {backend} {openFile} {saving} {place} />
      {:else if place.page === PREFERENCES}
        <PreferencesPage {backend} />
      {:else}
        <FilePage {backend} {openFile} {saving} {file} />
      {/if}
    </main>
  {/key}
</div>

<style>
  .pages {
    display: grid;
    grid-template-columns: var(--navigation) minmax(0, 1fr);
    min-height: 0;
  }

  .side {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    min-height: 0;
    border-inline-end: 1px solid var(--rule);
    background: var(--side);
  }

  .search {
    padding: var(--space-3) var(--space-3) 0;
  }

  main {
    /* Text that is only for screen readers stays inside, so it can't make the window scroll */
    position: relative;
    overflow: auto;
    scrollbar-gutter: stable;
    /* The place of the scrollbar is a part of the distance on the right */
    padding: var(--space-6) calc(var(--space-8) - var(--scrollbar)) var(--space-8) var(--space-8);
  }

  /* The same width as in Navigation.svelte */
  @media (width < 48rem) {
    .pages {
      grid-template-rows: auto minmax(0, 1fr);
      grid-template-columns: minmax(0, 1fr);
    }

    .side {
      grid-template-rows: auto auto;
      border-inline-end: 0;
      border-block-end: 1px solid var(--rule);
    }

    .search {
      padding: var(--space-2) var(--space-3) 0;
    }

    main {
      padding: var(--space-6) calc(var(--space-4) - var(--scrollbar)) var(--space-6) var(--space-4);
    }
  }
</style>
