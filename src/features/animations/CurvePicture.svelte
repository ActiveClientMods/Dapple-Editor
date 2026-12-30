<!-- The curve of an animation. The time goes to the right, and how far it is goes up. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Curve } from "../../settings/curves";
  import { drawCurve, type Frame, toLeft, toTop } from "./plot";

  /** What the picture shows. */
  interface Props {
    /** The curve. */
    curve: Curve;
    /** The part of the plane that is in view. */
    frame: Frame;
    /** How much of the time is over. Without it, nothing plays. */
    time?: number | undefined;
    /** What lies on top of the curve. */
    children?: Snippet;
  }

  const { curve, frame, time, children }: Props = $props();
</script>

<div class="picture">
  <div class="plane" aria-hidden="true">
    {#each [{ name: "Start", height: 0 }, { name: "End", height: 1 }] as { name, height } (name)}
      <div class="line" style:top={toTop(frame, height)}><span>{name}</span></div>
    {/each}
    <svg viewBox="0 0 100 100" preserveAspectRatio="none"><path d={drawCurve(curve, frame)} /></svg>
    {#if time !== undefined}
      <span class="dot" style:left={toLeft(time)} style:top={toTop(frame, curve(time))}></span>
    {/if}
  </div>
  {@render children?.()}
</div>

<style>
  .picture {
    position: relative;
    aspect-ratio: 3 / 2;
    border: 1px solid var(--control-rule);
    border-radius: var(--radius);
  }

  .plane {
    position: absolute;
    overflow: hidden;
    inset: 0;
  }

  .line {
    position: absolute;
    inset-inline: 0;
    border-block-start: 1px solid var(--rule);
  }

  /* Each word stands where a usual curve is far away from its line */
  .line span {
    position: absolute;
    inset-block-start: 0;
    inset-inline-end: var(--space-2);
    color: var(--text-muted);
    font: var(--type-small);
  }

  .line:nth-child(2) span {
    inset-block: auto 0;
    inset-inline: var(--space-2) auto;
  }

  svg {
    position: absolute;
    width: 100%;
    height: 100%;
  }

  path {
    fill: none;
    stroke: var(--action);
    stroke-width: 2px;
    vector-effect: non-scaling-stroke;
  }

  .dot {
    position: absolute;
    width: var(--space-3);
    height: var(--space-3);
    border-radius: 50%;
    background: var(--action);
    transform: translate(-50%, -50%);
  }
</style>
