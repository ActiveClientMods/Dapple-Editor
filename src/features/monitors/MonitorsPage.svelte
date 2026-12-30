<!-- The monitors as they stand on the desk, the settings of one of them, and those for all. -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import type { Setting } from "../../backend/generated/Setting";
  import Notice from "../../components/Notice.svelte";
  import Sheet from "../../components/Sheet.svelte";
  import { startingValue } from "../../settings/kinds";
  import { placeMonitors } from "../../settings/monitors";
  import type { SettingsPath } from "../../settings/values";
  import type { ConnectedMonitors } from "../../state/connected-monitors.svelte";
  import type { Editor } from "../../state/editor.svelte";
  import PageFrame from "../settings/PageFrame.svelte";
  import SettingRows from "../settings/SettingRows.svelte";
  import MonitorMap from "./MonitorMap.svelte";
  import MonitorSettings from "./MonitorSettings.svelte";
  import OtherMonitors from "./OtherMonitors.svelte";

  /** What the page needs. */
  interface Props {
    /** Its title. */
    title: string;
    /** One sentence that says what it is for. */
    summary: string;
    /** Changes the settings. */
    editor: Editor;
    /** Knows what is connected. */
    monitors: ConnectedMonitors;
    /** The settings of the page. */
    settings: readonly Setting[];
    /** The way to the setting that the page leads to when it appears. */
    target: SettingsPath;
  }

  const { title, summary, editor, monitors, settings, target }: Props = $props();

  /**
   * Finds out which monitor a setting belongs to.
   *
   * @param path - The way to the setting.
   * @returns The position of the monitor. It is the first one for a setting that belongs to none.
   */
  function monitorOf(path: SettingsPath): number {
    const [name, index] = path;
    return name === "monitors" && typeof index === "number" ? index : 0;
  }

  let chosen = $state(untrack(() => monitorOf(target)));

  /** What komorebi says about the settings of a single monitor. */
  const kind = $derived.by(() => {
    const list = settings.find(({ name }) => name === "monitors")?.kind;
    return list?.kind === "list" && list.item.kind === "group" ? list.item : undefined;
  });
  const value = $derived(editor.valueAt(["monitors"]));
  const count = $derived(Array.isArray(value) ? value.length : 0);
  const desktop = $derived(monitors.desktop);
  const placed = $derived(desktop ? placeMonitors(desktop, editor.valueAt(["display_index_preferences"])) : []);
  /** The positions in the file that no connected monitor uses. */
  const unused = $derived(
    Array.from({ length: count }, (_, index) => index).filter((index) => placed.every((one) => one.index !== index)),
  );
  /** The chosen monitor. It can be gone after undoing or removing something. */
  const shown = $derived(
    placed.some(({ index }) => index === chosen) || unused.includes(chosen)
      ? chosen
      : (placed[0]?.index ?? unused[0] ?? 0),
  );
  const isChanged = (index: number) => editor.isChanged(["monitors", index]);
  const choose = (index: number) => {
    chosen = index;
  };

  onMount(() => void monitors.look());
</script>

<!-- The user may have plugged something in -->
<svelte:window onfocus={() => void monitors.look()} />

<PageFrame {title} {summary} {target}>
  {#if monitors.failure}<Notice text={monitors.failure} />{/if}
  {#if kind && (value === undefined || Array.isArray(value))}
    <div class="choice">
      {#if placed.length > 0}
        <Sheet>
          <div class="desk"><MonitorMap monitors={placed} chosen={shown} {isChanged} onchoose={choose} /></div>
        </Sheet>
      {/if}
      <OtherMonitors indexes={unused} chosen={shown} {isChanged} onchoose={choose} />
      {#if desktop && !desktop.isCertain}
        <Notice
          kind="warning"
          text="komorebi isn't running, so Dapple can only guess which settings belong to which monitor."
        />
      {/if}
      {#if desktop?.unmeasuredVersion}
        <Notice
          kind="warning"
          text={`You have komorebi ${desktop.unmeasuredVersion}. The pictures of layouts were compared with another version, so details can differ.`}
        />
      {/if}
    </div>
    {#if placed.length > 0 || count > 0}
      {#key shown}
        <MonitorSettings
          {editor}
          index={shown}
          {count}
          settings={kind.settings}
          connected={placed.find(({ index }) => index === shown)?.monitor}
          onadd={() => {
            // The list has no gaps, so the monitors before this one need an entry too
            for (let index = count; index <= shown; index++) editor.add(["monitors"], startingValue(kind));
          }}
        />
      {/key}
    {/if}
    <section class="all">
      <h2>All monitors</h2>
      <Sheet><SettingRows {editor} path={[]} settings={settings.filter(({ name }) => name !== "monitors")} /></Sheet>
    </section>
  {:else}
    <Sheet><SettingRows {editor} path={[]} {settings} /></Sheet>
  {/if}
</PageFrame>

<style>
  .choice,
  section {
    display: grid;
    gap: var(--space-3);
  }

  .desk {
    padding: var(--space-6) var(--space-4);
  }

  .all {
    margin-block-start: var(--space-6);
  }

  h2 {
    font: var(--type-heading);
  }
</style>
