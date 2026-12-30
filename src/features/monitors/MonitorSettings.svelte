<!-- The settings of one monitor, or the way to give it some. -->
<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import X from "@lucide/svelte/icons/x";
  import type { Monitor } from "../../backend/generated/Monitor";
  import type { Setting } from "../../backend/generated/Setting";
  import Button from "../../components/Button.svelte";
  import Sheet from "../../components/Sheet.svelte";
  import type { Editor } from "../../state/editor.svelte";
  import SettingRows from "../settings/SettingRows.svelte";
  import { rowId } from "../settings/target";
  import Workspaces from "../workspaces/Workspaces.svelte";

  /** What it needs. */
  interface Props {
    /** Changes the settings. */
    editor: Editor;
    /** The position in the list of monitors. */
    index: number;
    /** How many monitors the file has settings for. */
    count: number;
    /** The settings that a monitor can have. */
    settings: readonly Setting[];
    /** The monitor that uses them, if it is connected. */
    connected: Monitor | undefined;
    /** Called when the user gives the monitor settings. */
    onadd: () => void;
  }

  /** A usual monitor, to draw the workspaces of one that isn't connected. */
  const USUAL = {
    area: { left: 0, top: 0, width: 1920, height: 1080 },
    workArea: { left: 0, top: 0, width: 1920, height: 1032 },
  };

  const { editor, index, count, settings, connected, onadd }: Props = $props();
  const path = $derived(["monitors", index]);
  const id = $props.id();
  /** What komorebi says about a workspace, if Dapple can show the workspaces as pictures. */
  const workspace = $derived.by(() => {
    const list = settings.find(({ name }) => name === "workspaces")?.kind;
    const value = editor.valueAt([...path, "workspaces"]);
    const isUsual = value === undefined || Array.isArray(value);
    return isUsual && list?.kind === "list" && list.item.kind === "group" ? list.item : undefined;
  });
</script>

<section id={rowId(path)} aria-labelledby={id}>
  <header>
    <h2 {id}>Monitor {index + 1}</h2>
    <p>
      {#if connected}
        {connected.name}. Without the taskbar, windows have {connected.workArea.width} × {connected.workArea.height}
        pixels.
      {:else}
        No connected monitor uses these settings.
      {/if}
    </p>
  </header>
  {#if index < count}
    {#if workspace}
      <Workspaces {editor} {index} monitor={connected ?? USUAL} kind={workspace} />
      <h3>For all workspaces of this monitor</h3>
      <Sheet><SettingRows {editor} {path} settings={settings.filter(({ name }) => name !== "workspaces")} /></Sheet>
    {:else}
      <Sheet><SettingRows {editor} {path} {settings} /></Sheet>
    {/if}
    <div class="remove">
      <Button
        icon={X}
        label={`Remove these settings of monitor ${index + 1}`}
        onclick={() => {
          editor.remove(path);
        }}
      >
        Remove these settings
      </Button>
      {#if index < count - 1}
        <p>The settings of the monitors after this one then move up.</p>
      {/if}
    </div>
  {:else}
    <p>The file has no settings for this monitor yet, so komorebi uses its defaults.</p>
    <div><Button icon={Plus} onclick={onadd}>Add settings</Button></div>
  {/if}
</section>

<style>
  section {
    display: grid;
    gap: var(--space-3);
  }

  .remove {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-4);
  }

  h2 {
    font: var(--type-heading);
  }

  h3 {
    margin-block-start: var(--space-4);
    font: var(--type-control);
  }

  p {
    max-width: var(--line-length);
    color: var(--text-muted);
  }
</style>
