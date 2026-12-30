<!-- All hotkeys of the script, in its order and with its headings. -->
<script lang="ts">
  import type { HotkeyGroup } from "../../backend/generated/HotkeyGroup";
  import Sheet from "../../components/Sheet.svelte";
  import type { Hotkeys } from "../../state/hotkeys.svelte";
  import HotkeyRow from "./HotkeyRow.svelte";
  import NewHotkey from "./NewHotkey.svelte";

  /** What it needs. */
  interface Props {
    /** Changes the script. */
    hotkeys: Hotkeys;
    /** The hotkeys. */
    groups: readonly HotkeyGroup[];
  }

  const { hotkeys, groups }: Props = $props();

  /**
   * Finds the title above a group.
   *
   * @param group - The group.
   * @returns The heading in the script, or one that fits.
   */
  function titleOf({ title, condition }: HotkeyGroup): string {
    return title ?? (condition === null ? "Hotkeys" : "Only sometimes");
  }
</script>

{#each groups as group, position (position)}
  <div class="group">
    <header>
      <h2>{titleOf(group)}</h2>
      {#if group.condition !== null}<p>Only while this is true: <code>{group.condition}</code></p>{/if}
    </header>
    <Sheet>
      <ul>
        {#each group.hotkeys as hotkey (hotkey.name.index)}
          <li><HotkeyRow {hotkeys} {hotkey} /></li>
        {/each}
      </ul>
    </Sheet>
    <NewHotkey {hotkeys} after={group.hotkeys.at(-1)?.name ?? null} place={titleOf(group)} />
  </div>
{:else}
  <p>The script has no hotkey yet.</p>
  <NewHotkey {hotkeys} after={null} place="the script" />
{/each}

<style>
  .group {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
  }

  h2 {
    font: var(--type-heading);
  }

  p {
    color: var(--text-muted);
    overflow-wrap: anywhere;
  }

  li + li {
    border-block-start: 1px solid var(--rule);
  }
</style>
