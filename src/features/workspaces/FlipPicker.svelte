<!-- Chooses how a layout is mirrored, by its picture. -->
<script lang="ts">
  import { type Flip, FLIPS } from "../../layouts/flip";
  import type { Rectangle } from "../../layouts/rectangle";
  import { sketch } from "../../layouts/sketch";
  import PicturePicker from "./PicturePicker.svelte";

  /** What the picker needs. */
  interface Props {
    /** The layout that is mirrored. */
    layout: string;
    /** How it is mirrored now. Without a value, it isn't. */
    value: Flip | undefined;
    /** The shape of the monitor. */
    area: Rectangle;
    /** How many windows the pictures show. */
    count: number;
    /** The id of the element with the name of the setting. */
    labelledby: string;
    /** Called with another way, or with nothing for the layout as it is. */
    onchange: (value: Flip | undefined) => void;
  }

  /** What the ways to mirror are called. */
  const TEXTS: Readonly<Record<Flip, string>> = {
    Horizontal: "Left and right",
    Vertical: "Top and bottom",
    HorizontalAndVertical: "Both",
  };

  const { layout, value, area, count, labelledby, onchange }: Props = $props();
  const ways = [undefined, ...FLIPS];
  const options = $derived(
    ways.map((flip) => ({ text: flip ? TEXTS[flip] : "Not mirrored", windows: sketch(layout, area, count, flip) })),
  );
</script>

<PicturePicker
  {options}
  chosen={ways.indexOf(value)}
  {area}
  {labelledby}
  onchange={(position: number) => {
    onchange(ways[position]);
  }}
/>
