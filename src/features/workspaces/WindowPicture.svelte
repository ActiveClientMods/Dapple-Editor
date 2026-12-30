<!-- Windows on a monitor, to scale. They glide to a new place. Without a script, they are only a picture. -->
<script lang="ts">
  import { placeIn } from "../../components/placement";
  import type { Rectangle } from "../../layouts/rectangle";

  /** What the picture shows. */
  interface Props {
    /** The whole monitor. */
    area: Rectangle;
    /** The monitor without the taskbar. */
    workArea: Rectangle;
    /** The windows in their order. */
    windows: readonly Rectangle[];
    /** Whether there is space to number the windows. */
    hasNumbers?: boolean;
  }

  const { area, workArea, windows, hasNumbers = false }: Props = $props();
</script>

<span class={["picture", { small: !hasNumbers }]} style:--ratio={area.width / area.height} aria-hidden="true">
  <span class="work-area" style={placeIn(workArea, area)}></span>
  {#each windows as window, index (index)}
    <span class="window" style={placeIn(window, area)}>{hasNumbers ? index + 1 : ""}</span>
  {/each}
</span>

<style>
  .picture {
    position: relative;
    display: block;
    /* A monitor that stands upright would be too tall otherwise */
    width: min(100%, var(--tallest) * var(--ratio));
    aspect-ratio: var(--ratio);
    margin-inline: auto;
    overflow: hidden;
    border: 1px solid var(--control-rule);
    border-radius: var(--radius);
    background: var(--rule);
    --tallest: 22rem;
  }

  .small {
    --tallest: 5rem;
    border-radius: var(--radius-inner);
  }

  .work-area,
  .window {
    position: absolute;
  }

  .work-area {
    background: var(--hover);
  }

  .window {
    display: grid;
    place-items: center;
    overflow: hidden;
    border: 1px solid var(--control-rule);
    border-radius: var(--radius-inner);
    background: var(--raised);
    color: var(--text-muted);
    font: var(--type-control);
    transition-duration: var(--slow);
    transition-property: left, top, width, height, opacity;
    transition-timing-function: var(--ease);
  }

  /* At this size, a radius would make small windows round */
  .small .window {
    border-radius: 1px;
  }

  @starting-style {
    .window {
      opacity: 0;
    }
  }
</style>
