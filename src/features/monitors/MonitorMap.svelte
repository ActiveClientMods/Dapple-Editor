<!-- The connected monitors as they stand on the desk, to scale. One of them is chosen. -->
<script lang="ts">
  import ChangeMark from "../../components/ChangeMark.svelte";
  import { placeIn } from "../../components/placement";
  import { surround } from "../../layouts/rectangle";
  import type { PlacedMonitor } from "../../settings/monitors";

  /** What the map needs. */
  interface Props {
    /** The monitors, at least one. */
    monitors: readonly PlacedMonitor[];
    /** The position of the settings that are chosen. */
    chosen: number;
    /** Tells whether the settings at a position were changed. */
    isChanged: (index: number) => boolean;
    /** Called with a position when its monitor is chosen. */
    onchoose: (index: number) => void;
  }

  const { monitors, chosen, isChanged, onchoose }: Props = $props();
  const desk = $derived(surround(monitors.map(({ monitor }) => monitor.area)));
</script>

<ul aria-label="Connected monitors" style:--ratio={desk.width / desk.height}>
  {#each monitors as { monitor: { name, area, workArea }, index } (index)}
    <li style={placeIn(area, desk)}>
      <button
        type="button"
        aria-pressed={index === chosen}
        onclick={() => {
          onchoose(index);
        }}
      >
        <!-- What is left of the monitor beside it is the taskbar -->
        <span class="work-area" style={placeIn(workArea, area)}></span>
        <span class="text">
          <span class="title">
            {#if isChanged(index)}<ChangeMark />{/if}
            Monitor {index + 1}
          </span>
          <span class="detail">{name}</span>
          <span class="detail">{area.width} × {area.height}</span>
        </span>
      </button>
    </li>
  {/each}
</ul>

<style>
  ul {
    position: relative;
    width: min(100%, 14rem * var(--ratio));
    margin-inline: auto;
    aspect-ratio: var(--ratio);
  }

  li {
    position: absolute;
    /* The line between two monitors stays visible */
    padding: 2px;
  }

  /* The ring around the focus lies above the other monitors */
  li:focus-within {
    z-index: 1;
  }

  button {
    position: relative;
    display: grid;
    place-content: center;
    width: 100%;
    height: 100%;
    padding: 0;
    overflow: hidden;
    border: 1px solid var(--control-rule);
    border-radius: var(--radius);
    background: var(--rule);
    color: var(--text);
  }

  .work-area {
    position: absolute;
    background: var(--paper);
  }

  button:hover .work-area {
    background: var(--hover);
  }

  [aria-pressed="true"] {
    border: 2px solid var(--action);
  }

  [aria-pressed="true"] .work-area {
    background: var(--selected);
  }

  .text {
    position: relative;
    display: grid;
    justify-items: center;
    padding: var(--space-1);
    min-width: 0;
  }

  .title,
  .detail {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .title {
    display: flex;
    align-items: baseline;
    gap: var(--space-1);
    font: var(--type-control);
  }

  .detail {
    color: var(--text-muted);
    font: var(--type-small);
  }
</style>
