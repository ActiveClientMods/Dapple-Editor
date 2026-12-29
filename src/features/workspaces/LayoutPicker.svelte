<!-- Chooses a layout by its picture. -->
<script lang="ts">
  import type { Choice } from "../../backend/generated/Choice";
  import type { JsonValue } from "../../backend/generated/serde_json/JsonValue";
  import type { Rectangle } from "../../layouts/rectangle";
  import { sketch } from "../../layouts/sketch";
  import { isSame } from "../../settings/values";
  import { splitWords, toText } from "../../settings/words";
  import PicturePicker from "./PicturePicker.svelte";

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

  const { choices, value, area, count, labelledby, onchange }: Props = $props();
  const shown = $derived(choices.filter((choice) => !choice.isOutdated || isSame(choice.value, value)));
  const options = $derived(
    shown.map((choice) => ({
      text: splitWords(toText(choice.value)),
      windows: sketch(toText(choice.value), area, count),
    })),
  );
</script>

<PicturePicker
  {options}
  chosen={shown.findIndex((choice) => isSame(choice.value, value))}
  {area}
  {labelledby}
  onchange={(position: number) => {
    const choice = shown[position];
    if (choice) onchange(choice.value);
  }}
/>
