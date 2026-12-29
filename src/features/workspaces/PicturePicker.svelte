<!-- Chooses one of several arrangements of windows by its picture. -->
<script lang="ts">
  import type { Rectangle } from "../../layouts/rectangle";
  import WindowPicture from "./WindowPicture.svelte";

  /** One of the arrangements. */
  interface Option {
    /** Its name. */
    text: string;
    /** Its windows. There are none if Dapple can't draw it. */
    windows: readonly Rectangle[];
  }

  /** What the picker needs. */
  interface Props {
    /** The arrangements. */
    options: readonly Option[];
    /** The position of the chosen one. With -1, none of them is chosen. */
    chosen: number;
    /** The shape of the monitor. */
    area: Rectangle;
    /** The id of the element with the name of the setting. */
    labelledby: string;
    /** Called with the position of another one. */
    onchange: (position: number) => void;
  }

  const { options, chosen, area, labelledby, onchange }: Props = $props();
  const id = $props.id();
</script>

<div role="radiogroup" aria-labelledby={labelledby}>
  {#each options as { text, windows }, position (position)}
    <label>
      <input
        class="unseen"
        type="radio"
        name={id}
        value={position}
        checked={position === chosen}
        onchange={() => {
          onchange(position);
        }}
      />
      <WindowPicture {area} workArea={area} {windows} />
      <span>{text}</span>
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
