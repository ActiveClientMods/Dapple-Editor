<!-- A workspace as komorebi will arrange it, with as many windows as the user likes. -->
<script lang="ts">
  import type { Monitor } from "../../backend/generated/Monitor";
  import Slider from "../../components/Slider.svelte";
  import type { WorkspacePlan } from "../../settings/plan-workspace";
  import { splitWords } from "../../settings/words";
  import WindowPicture from "./WindowPicture.svelte";

  /** What the preview needs. */
  interface Props {
    /** The monitor of the workspace. */
    monitor: Pick<Monitor, "area" | "workArea">;
    /** Where the windows go. */
    plan: WorkspacePlan;
    /** The layout that the workspace has when no rule changes it. */
    layout: string;
    /** How many windows there are. */
    count: number;
  }

  /** The most windows to try. */
  const MOST = 8;

  let { monitor, plan, layout, count = $bindable() }: Props = $props();
  const id = $props.id();
  const words = $derived(count === 1 ? "1 window" : `${count} windows`);
</script>

<div class="preview" role="group" aria-label="Preview">
  <WindowPicture {...monitor} windows={plan.kind === "drawn" ? plan.windows : []} hasNumbers />
  <div class="count">
    <Slider
      value={count}
      smallest={1}
      largest={MOST}
      step={1}
      labelledby={id}
      text={words}
      oninput={(value: number) => {
        count = value;
      }}
    />
    <span {id}>{words}</span>
  </div>
  {#if plan.kind === "loose"}
    <p>komorebi doesn't arrange windows on this workspace.</p>
  {:else if plan.kind === "unknown"}
    <p>Dapple can't draw the layout {splitWords(plan.layout)}.</p>
  {:else if plan.layout !== layout}
    <p>With {words}, a rule changes the layout to {splitWords(plan.layout)}.</p>
  {/if}
</div>

<style>
  .preview {
    display: grid;
    gap: var(--space-2);
  }

  .count {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  /* The slider keeps its length when the number changes */
  .count span {
    min-width: 4.5rem;
  }

  p {
    color: var(--text-muted);
  }
</style>
