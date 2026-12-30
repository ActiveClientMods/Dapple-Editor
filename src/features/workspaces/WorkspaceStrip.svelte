<!-- The workspaces of a monitor side by side, each with a small picture. One of them is chosen. -->
<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import type { Monitor } from "../../backend/generated/Monitor";
  import Button from "../../components/Button.svelte";
  import ChangeMark from "../../components/ChangeMark.svelte";
  import type { WorkspacePlan } from "../../settings/plan-workspace";
  import WindowPicture from "./WindowPicture.svelte";

  /** What the strip shows of a workspace. */
  interface Entry {
    /** Its name. */
    name: string;
    /** Where its windows go. */
    plan: WorkspacePlan;
    /** Whether saving would change it. */
    isChanged: boolean;
  }

  /** What the strip needs. */
  interface Props {
    /** The monitor of the workspaces. */
    monitor: Pick<Monitor, "area" | "workArea">;
    /** The workspaces. */
    entries: readonly Entry[];
    /** The position of the chosen one. */
    chosen: number;
    /** Called with a position when it is chosen. */
    onchoose: (index: number) => void;
    /** Called when the user wants another workspace. */
    onadd: () => void;
  }

  const { monitor, entries, chosen, onchoose, onadd }: Props = $props();
</script>

<div>
  <ul aria-label="Workspaces">
    {#each entries as { name, plan, isChanged }, index (index)}
      <li>
        <button
          type="button"
          aria-pressed={index === chosen}
          onclick={() => {
            onchoose(index);
          }}
        >
          <WindowPicture {...monitor} windows={plan.kind === "drawn" ? plan.windows : []} />
          <span class="name">
            {#if isChanged}<ChangeMark />{/if}
            <span class="text">{name === "" ? `Workspace ${index + 1}` : name}</span>
          </span>
        </button>
      </li>
    {/each}
  </ul>
  <Button icon={Plus} label="Add workspace" onclick={onadd}>Add</Button>
</div>

<style>
  div,
  ul {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  button {
    display: grid;
    gap: var(--space-1);
    width: 7rem;
    padding: var(--space-2);
    border: 1px solid transparent;
    border-radius: var(--radius);
    background: none;
    color: var(--text);
    font: var(--type-body);
  }

  button:hover {
    background: var(--hover);
  }

  [aria-pressed="true"] {
    border-color: var(--action);
    background: var(--selected);
    font: var(--type-control);
  }

  .name {
    display: flex;
    justify-self: center;
    min-width: 0;
    /* Leaves space for the dot */
    max-width: calc(100% - var(--space-2));
  }

  .text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
