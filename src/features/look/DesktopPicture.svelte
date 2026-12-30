<!-- A part of a desktop with invented windows, their borders and their tabs, to scale. -->
<script lang="ts">
  import type { Rectangle } from "../../layouts/rectangle";
  import type { Focus, Look } from "../../settings/look";
  import { arrangeScene, DESKTOP } from "./scene";

  /** What the picture shows. */
  interface Props {
    /** How komorebi draws what is around windows. */
    look: Look;
    /** What has the focus. */
    focus: Focus;
  }

  const { look, focus }: Props = $props();
  const spots = $derived(arrangeScene(look, focus));

  /** How much smaller letters are than the size of a font in the settings. */
  const LETTERS = 0.87;

  /** The size of the font in tabs if the file names none, in pixels. */
  const TAB_FONT = 21;

  /**
   * Writes a length on the desktop as one in the picture.
   *
   * @param length - The length in pixels.
   * @returns The style.
   */
  function toLength(length: number): string {
    return `calc(var(--pixel) * ${length})`;
  }

  /**
   * Puts something at its place.
   *
   * @param area - The place on the desktop.
   * @returns The styles.
   */
  function placeAt({ left, top, width, height }: Rectangle): string {
    return [
      `left: ${toLength(left)}`,
      `top: ${toLength(top)}`,
      `width: ${toLength(Math.max(0, width))}`,
      `height: ${toLength(Math.max(0, height))}`,
    ].join("; ");
  }
</script>

<div class="picture" style:aspect-ratio={DESKTOP.width / DESKTOP.height} aria-hidden="true">
  <div class="desktop" style:--pixel={`${100 / DESKTOP.width}cqi`}>
    {#each spots as { title, window, around, state, bar, tabs } (state + title)}
      {#if look.border && !look.border.isThin}
        <div class="around" style={placeAt(around)}>
          <div
            class={["border", { round: look.border.isRound }]}
            style:inset={toLength(-look.border.offset)}
            style:--width={toLength(Math.max(0, look.border.width))}
            style:--colour={look.border.colours[state]}
          ></div>
        </div>
      {/if}
      {#if tabs.length > 0}
        <div class="tabs" style={placeAt(bar)}>
          {#each tabs as { text, area, isOnTop } (text)}
            <div
              class={["tab", { round: look.border?.isRound ?? true }]}
              style={placeAt(area)}
              style:--back={look.tabs.background}
              style:--front={isOnTop ? look.tabs.focused : look.tabs.unfocused}
              style:font-family={look.tabs.family}
              style:font-size={toLength((look.tabs.size ?? TAB_FONT) * LETTERS)}
            >
              {text}
            </div>
          {/each}
        </div>
      {/if}
      <div
        class={["window", { thin: look.border?.isThin }]}
        style={placeAt(window)}
        style:opacity={look.isTransparent && state === "unfocused" ? look.fadedOpacity : undefined}
        style:--colour={look.border?.colours[state]}
      >
        <span>{title}</span>
      </div>
    {/each}
  </div>
</div>

<style>
  .picture {
    overflow: hidden;
    border: 1px solid var(--control-rule);
    border-radius: var(--radius);
    container-type: inline-size;
  }

  /* The stripes show how far a window can be seen through */
  .desktop {
    position: relative;
    height: 100%;
    background: repeating-linear-gradient(
      -45deg,
      color-mix(in oklch, var(--control-rule) 60%, var(--paper)) 0 calc(var(--pixel) * 24),
      color-mix(in oklch, var(--control-rule) 40%, var(--paper)) 0 calc(var(--pixel) * 48)
    );
  }

  .around,
  .border,
  .tabs,
  .tab,
  .window {
    position: absolute;
  }

  .around,
  .tabs {
    overflow: hidden;
  }

  .border {
    /* Not a real border, as browsers round its width down to whole pixels. That would leave a gap */
    box-shadow: inset 0 0 0 var(--width) var(--colour, var(--control-rule));
  }

  .border.round {
    border-radius: calc(var(--width) + var(--pixel) * 8);
  }

  .tab {
    display: grid;
    place-items: center;
    overflow: hidden;
    background: var(--back, var(--control-rule));
    color: var(--front, var(--paper));
    font-family: Arial, sans-serif;
    font-weight: 700;
    line-height: 1;
    white-space: nowrap;
  }

  .tab.round {
    border-radius: calc(var(--pixel) * 10);
  }

  .window {
    overflow: hidden;
    border: 1px solid var(--control-rule);
    border-radius: calc(var(--pixel) * 8);
    background: var(--raised);
    color: var(--text-muted);
  }

  .window.thin {
    border-color: var(--colour, var(--control-rule));
  }

  .window span {
    display: block;
    padding: calc(var(--pixel) * 10) calc(var(--pixel) * 14);
    border-block-end: 1px solid var(--rule);
    font: var(--type-small);
  }
</style>
