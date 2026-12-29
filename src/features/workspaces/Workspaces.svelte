<!-- The workspaces of a monitor, and the settings of one of them. -->
<script lang="ts">
  import { untrack } from "svelte";
  import type { Kind } from "../../backend/generated/Kind";
  import type { Monitor } from "../../backend/generated/Monitor";
  import { startingValue } from "../../settings/kinds";
  import { planWorkspace } from "../../settings/plan-workspace";
  import { isObject } from "../../settings/values";
  import type { Editor } from "../../state/editor.svelte";
  import { getTarget } from "../settings/target";
  import WorkspaceSettings from "./WorkspaceSettings.svelte";
  import WorkspaceStrip from "./WorkspaceStrip.svelte";

  /** What it needs. */
  interface Props {
    /** Changes the settings. */
    editor: Editor;
    /** The position of the monitor in the file. */
    index: number;
    /** The monitor. */
    monitor: Pick<Monitor, "area" | "workArea">;
    /** What komorebi says about a workspace. */
    kind: Extract<Kind, { kind: "group" }>;
  }

  /** How many windows a small picture has. */
  const FEW = 3;

  const { editor, index, monitor, kind }: Props = $props();
  const path = $derived(["monitors", index, "workspaces"]);
  const target = getTarget();
  /** The workspace that the page leads to, if it is on this monitor. */
  const first = untrack(() => (target[0] === "monitors" && target[1] === index ? Number(target[3] ?? 0) : 0));
  let chosen = $state(first);

  const value = $derived(editor.valueAt(path));
  const workspaces = $derived(Array.isArray(value) ? value : []);
  /** The chosen workspace. It can be gone after undoing or removing something. */
  const shown = $derived(Math.max(0, Math.min(chosen, workspaces.length - 1)));

  /**
   * Works out where windows go.
   *
   * @param workspace - The position of the workspace.
   * @param count - The number of windows.
   * @returns Their places.
   */
  function plan(workspace: number, count: number) {
    const { whole, settings: known } = editor;
    return planWorkspace({ whole, known, monitor: index, workspace, workArea: monitor.workArea, count });
  }

  const entries = $derived(
    workspaces.map((workspace, position) => ({
      name: isObject(workspace) && typeof workspace["name"] === "string" ? workspace["name"] : "",
      plan: plan(position, FEW),
      isChanged: editor.isChanged([...path, position]),
    })),
  );

  /** Adds a workspace at the end and chooses it. Its name is its number. */
  function add(): void {
    const start = startingValue(kind);
    editor.add(path, isObject(start) ? { ...start, name: String(workspaces.length + 1) } : start);
    chosen = workspaces.length;
  }
</script>

<div>
  <WorkspaceStrip
    {monitor}
    {entries}
    chosen={shown}
    onchoose={(position: number) => {
      chosen = position;
    }}
    onadd={add}
  />
  {#if workspaces.length > 0}
    {#key shown}
      <WorkspaceSettings
        {editor}
        path={[...path, shown]}
        settings={kind.settings}
        {monitor}
        plan={(count: number) => plan(shown, count)}
      />
    {/key}
  {/if}
</div>

<style>
  div {
    display: grid;
    gap: var(--space-4);
  }
</style>
