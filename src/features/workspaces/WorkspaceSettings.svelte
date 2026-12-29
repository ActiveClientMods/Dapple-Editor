<!-- One workspace: its preview, and next to it the settings that change it. -->
<script lang="ts">
  import X from "@lucide/svelte/icons/x";
  import type { Monitor } from "../../backend/generated/Monitor";
  import type { JsonValue } from "../../backend/generated/serde_json/JsonValue";
  import type { Setting } from "../../backend/generated/Setting";
  import Button from "../../components/Button.svelte";
  import { isKnownLayout } from "../../layouts/arrange";
  import { type Flip, toFlip } from "../../layouts/flip";
  import { optionsOf } from "../../settings/layout-options";
  import type { WorkspacePlan } from "../../settings/plan-workspace";
  import type { SettingsPath } from "../../settings/values";
  import { toText } from "../../settings/words";
  import type { Editor } from "../../state/editor.svelte";
  import SettingRows from "../settings/SettingRows.svelte";
  import { rowId } from "../settings/target";
  import FlipPicker from "./FlipPicker.svelte";
  import LayoutPicker from "./LayoutPicker.svelte";
  import WorkspacePreview from "./WorkspacePreview.svelte";

  /** What it needs. */
  interface Props {
    /** Changes the settings. */
    editor: Editor;
    /** The way to the workspace. */
    path: SettingsPath;
    /** The settings that a workspace can have. */
    settings: readonly Setting[];
    /** The monitor of the workspace. */
    monitor: Pick<Monitor, "area" | "workArea">;
    /** Works out where a number of windows goes. */
    plan: (count: number) => WorkspacePlan;
  }

  /** The settings that people look for first. The others follow in the order of komorebi. */
  const FIRST = [
    "name",
    "layout",
    "layout_flip",
    "layout_options",
    "layout_rules",
    "layout_options_rules",
    "workspace_padding",
    "container_padding",
  ];

  const { editor, path, settings, monitor, plan }: Props = $props();
  let count = $state(3);
  const ordered = $derived([
    ...FIRST.flatMap((name) => settings.find((setting) => setting.name === name) ?? []),
    ...settings.filter(({ name }) => !FIRST.includes(name)),
  ]);
  const layout = $derived(settings.find(({ name }) => name === "layout"));
  const value = $derived(editor.valueAt([...path, "layout"]) ?? layout?.default ?? undefined);
  const layoutName = $derived(value === undefined ? "" : toText(value));
  const optionsPath = $derived([...path, "layout_options"]);
  const options = $derived(settings.find(({ name }) => name === "layout_options"));

  /** The fields that show pictures or only what counts for the layout. Without a known layout, the usual ones do. */
  const fields = $derived({
    ...(layout?.kind.kind === "choice" && { layout: layoutPicker }),
    ...(isKnownLayout(layoutName) && { layout_flip: flipPicker }),
    ...(options?.kind.kind === "group" && { layout_options: optionRows }),
  });
</script>

{#snippet layoutPicker(labelledby: string)}
  {#if layout?.kind.kind === "choice"}
    <LayoutPicker
      choices={layout.kind.choices}
      {value}
      area={monitor.workArea}
      {count}
      {labelledby}
      onchange={(next: JsonValue) => {
        editor.set([...path, "layout"], next);
      }}
    />
  {/if}
{/snippet}

{#snippet flipPicker(labelledby: string)}
  {#if layoutName === "Scrolling"}
    <p>A layout that scrolls can't be mirrored.</p>
  {:else}
    <FlipPicker
      layout={layoutName}
      value={toFlip(editor.valueAt([...path, "layout_flip"]))}
      area={monitor.workArea}
      {count}
      {labelledby}
      onchange={(flip: Flip | undefined) => {
        const flipPath = [...path, "layout_flip"];
        if (flip) editor.set(flipPath, flip);
        else editor.remove(flipPath);
      }}
    />
  {/if}
{/snippet}

{#snippet optionRows()}
  {#if options?.kind.kind === "group"}
    <SettingRows
      {editor}
      path={optionsPath}
      settings={optionsOf(options.kind.settings, layoutName, editor.valueAt(optionsPath))}
    />
  {/if}
{/snippet}

<div class="workspace" id={rowId(path)}>
  <div class="preview">
    <WorkspacePreview {monitor} plan={plan(count)} layout={layoutName} bind:count />
  </div>
  <div class="settings">
    <SettingRows {editor} {path} settings={ordered} {fields} />
    <Button
      icon={X}
      onclick={() => {
        editor.remove(path);
      }}
    >
      Remove this workspace
    </Button>
  </div>
</div>

<style>
  .workspace {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 24rem;
    align-items: start;
    gap: var(--space-4) var(--space-8);
  }

  /* It stays in view while the settings scroll by */
  .preview {
    position: sticky;
    grid-area: 1 / 2;
    inset-block-start: 0;
  }

  .settings {
    display: grid;
    justify-items: start;
    gap: var(--space-2);
    container: page / inline-size;
  }

  p {
    color: var(--text-muted);
  }

  .settings > :global(ul) {
    justify-self: stretch;
  }

  @container page (width < 46rem) {
    .workspace {
      grid-template-columns: minmax(0, 1fr);
    }

    .preview {
      position: static;
      grid-area: auto;
    }
  }
</style>
