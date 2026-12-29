<!-- Chooses a layout by its picture. -->
<script lang="ts">
  import type { Choice } from "../../backend/generated/Choice";
  import type { JsonValue } from "../../backend/generated/serde_json/JsonValue";
  import { arrange, isKnownLayout } from "../../layouts/arrange";
  import { PLAIN_OPTIONS } from "../../layouts/layout";
  import { inset, type Rectangle } from "../../layouts/rectangle";
  import { isSame } from "../../settings/values";
  import { splitWords, toText } from "../../settings/words";
  import WindowPicture from "./WindowPicture.svelte";

  /** What the picker needs. */
  interface Props {
    /** The layouts of the installed komorebi. */
    choices: readonly Choice[];
    /** The layout that the workspace has. */
    value: JsonValue | undefined;
    /** The shape of the monitor. */
    area: Rectangle;
    /** How many windows the pictures show. */
    count: number;
    /** The id of the element with the name of the setting. */
    labelledby: string;
    /** Called with another layout. */
    onchange: (value: JsonValue) => void;
  }

  /** The space around a window in a picture, as a share of the shorter side. */
  const GAP = 0.02;

  const { choices, value, area, count, labelledby, onchange }: Props = $props();
  const id = $props.id();
  const shown = $derived(choices.filter((choice) => !choice.isOutdated || isSame(choice.value, value)));

  /**
   * Arranges the windows of a picture.
   *
   * @param layout - The name of the layout.
   * @returns The windows. There are none if Dapple can't draw this layout.
   */
  function draw(layout: string): Rectangle[] {
    if (!isKnownLayout(layout)) return [];
    const gap = Math.min(area.width, area.height) * GAP;
    const task = { area: inset(area, gap), count, focused: count - 1, options: PLAIN_OPTIONS };
    return arrange(layout, task).map((window) => inset(window, gap));
  }
</script>

<div role="radiogroup" aria-labelledby={labelledby}>
  {#each shown as choice (choice.value)}
    <label>
      <input
        class="unseen"
        type="radio"
        name={id}
        value={toText(choice.value)}
        checked={isSame(choice.value, value)}
        onchange={() => {
          onchange(choice.value);
        }}
      />
      <WindowPicture {area} workArea={area} windows={draw(toText(choice.value))} />
      <span>{splitWords(toText(choice.value))}</span>
    </label>
  {/each}
</div>

<style>
  div {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(6.5rem, 1fr));
    gap: var(--space-2);
    width: 100%;
    padding-block: var(--space-2);
  }

  label {
    position: relative;
    display: grid;
    align-content: start;
    gap: var(--space-1);
    padding: var(--space-2);
    border: 1px solid transparent;
    border-radius: var(--radius);
    color: var(--text-muted);
    font: var(--type-small);
    text-align: center;
    cursor: pointer;
  }

  label:hover {
    background: var(--hover);
  }

  label:has(:checked) {
    border-color: var(--action);
    background: var(--selected);
    color: var(--text);
  }

  label:has(:focus-visible) {
    outline: 2px solid var(--action);
    outline-offset: 2px;
  }
</style>
