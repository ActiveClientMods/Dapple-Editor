<!-- The changes one below the other. Each leads to its setting and can be taken back alone. -->
<script lang="ts">
  import type { PathStep } from "../../backend/generated/PathStep";
  import type { SettingChange } from "../../backend/generated/SettingChange";
  import Button from "../../components/Button.svelte";
  import Notice from "../../components/Notice.svelte";
  import Sheet from "../../components/Sheet.svelte";
  import { nameOf, writePath } from "../../settings/describe-change";
  import type { Editor } from "../../state/editor.svelte";
  import type { Place } from "../../state/place.svelte";
  import ChangedValues from "../saving/ChangedValues.svelte";

  /** What it needs. */
  interface Props {
    /** Changes the settings. */
    editor: Editor;
    /** The changes. */
    changes: readonly SettingChange[];
    /** The ways to settings that keep their old value until komorebi is restarted. */
    keptUntilRestart: readonly (readonly PathStep[])[];
    /** The page that is shown. */
    place: Place;
  }

  const { editor, changes, keptUntilRestart, place }: Props = $props();
  const kept = $derived(new Set(keptUntilRestart.map(writePath)));

  /**
   * Takes one change back. Its row goes away, so the focus moves to the same button of the next one.
   *
   * @param change - The change.
   * @param button - The button in its row.
   */
  function discard(change: SettingChange, button: HTMLElement): void {
    const row = button.closest("li");
    const next = row?.nextElementSibling ?? row?.previousElementSibling;
    next?.querySelector<HTMLElement>("button:last-child")?.focus();
    editor.restore(change.path);
  }
</script>

<div>
  <h2>Changes</h2>
  <Sheet>
    <ul>
      {#each changes as change (writePath(change.path))}
        <li>
          <div class="what">
            <ChangedValues {change} />
            {#if kept.has(writePath(change.path))}
              <Notice kind="warning" text="komorebi keeps using the old value until you restart it." />
            {/if}
          </div>
          <div class="actions">
            <Button
              label={`Show: ${nameOf(change.path)}`}
              onclick={() => {
                place.show(change.path);
              }}
            >
              Show
            </Button>
            <Button
              label={`Discard: ${nameOf(change.path)}`}
              onclick={(button: HTMLElement) => {
                discard(change, button);
              }}
            >
              Discard
            </Button>
          </div>
        </li>
      {/each}
    </ul>
  </Sheet>
</div>

<style>
  h2 {
    margin-block-end: var(--space-2);
    font: var(--type-heading);
  }

  li {
    display: flex;
    flex-wrap: wrap;
    align-items: start;
    justify-content: space-between;
    gap: var(--space-2) var(--space-4);
    padding: var(--space-3) var(--space-4);
  }

  li + li {
    border-block-start: 1px solid var(--rule);
  }

  .what {
    display: grid;
    flex: 1 1 14rem;
    gap: var(--space-1);
    min-width: 0;
  }

  .actions {
    display: flex;
    gap: var(--space-2);
  }
</style>
