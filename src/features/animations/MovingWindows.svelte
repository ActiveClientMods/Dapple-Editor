<!-- Two invented windows that change places, or pass the focus on. -->
<script lang="ts">
  import type { Animated } from "../../settings/animation";

  /** What the picture shows. */
  interface Props {
    /** What is animated. */
    animated: Animated;
    /** How far it is. 0 is the start and 1 the end, but a curve can go beyond both. */
    progress: number;
    /** How opaque a window without the focus is, from 0 to 1. */
    opacity: number;
  }

  const { animated, progress, opacity }: Props = $props();
  const shift = $derived(animated === "movement" ? progress : 0);
  const fade = $derived(animated === "transparency" ? progress * (1 - opacity) : 0);
</script>

<div class={["desktop", animated]} aria-hidden="true">
  <div class="window" style:--shift={shift} style:opacity={1 - fade}><span>Songs</span></div>
  <div class="window" style:--shift={-shift} style:opacity={animated === "transparency" ? opacity + fade : 1}>
    <span>To do</span>
  </div>
</div>

<style>
  /* The stripes show how far a window can be seen through */
  .desktop {
    display: grid;
    overflow: hidden;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-2);
    height: calc(var(--space-12) * 2);
    padding: var(--space-2);
    border: 1px solid var(--control-rule);
    border-radius: var(--radius);
    background: repeating-linear-gradient(
      -45deg,
      color-mix(in oklch, var(--control-rule) 60%, var(--paper)) 0 var(--space-3),
      color-mix(in oklch, var(--control-rule) 40%, var(--paper)) 0 var(--space-6)
    );
  }

  .window {
    border: 1px solid var(--control-rule);
    border-radius: var(--radius-inner);
    background: var(--raised);
    color: var(--text-muted);
    font: var(--type-small);
    transform: translateX(calc(var(--shift) * (100% + var(--space-2))));
  }

  /* The window that was moved passes above the other one */
  .movement .window:first-child {
    z-index: 1;
  }

  .window span {
    display: block;
    padding: var(--space-1) var(--space-2);
    border-block-end: 1px solid var(--rule);
  }
</style>
