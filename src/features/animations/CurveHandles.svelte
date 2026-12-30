<!-- The two handles of an own curve. They can be dragged, or moved with the arrow keys. -->
<script lang="ts">
  import type { Handles } from "../../settings/curves";
  import { type Frame, limitPoint, type Point, toLeft, toPoint, toTop } from "./plot";

  /** What the handles need. */
  interface Props {
    /** Where they are. */
    handles: Handles;
    /** The part of the plane that is in view. It stays the same while a handle moves. */
    frame: Frame;
    /** Called while a handle moves. */
    onmove: (handles: Handles) => void;
    /** Called when it is let go. */
    onend: () => void;
  }

  /** How far a handle goes with an arrow key, and together with Shift. */
  const [STEP, LARGE_STEP] = [0.01, 0.1];

  /** The arrow keys, with their directions. */
  const DIRECTIONS: Readonly<Record<string, Point>> = {
    ArrowLeft: { time: -1, value: 0 },
    ArrowRight: { time: 1, value: 0 },
    ArrowUp: { time: 0, value: 1 },
    ArrowDown: { time: 0, value: -1 },
  };

  const { handles, frame, onmove, onend }: Props = $props();
  const id = $props.id();
  let plane: HTMLElement;
  /** The handle that is dragged. */
  let dragged = $state<number>();
  const points = $derived([
    { name: "First handle", anchor: { time: 0, value: 0 }, time: handles[0], value: handles[1] },
    { name: "Second handle", anchor: { time: 1, value: 1 }, time: handles[2], value: handles[3] },
  ]);

  /**
   * Moves a handle.
   *
   * @param index - Its position.
   * @param point - Where it goes.
   */
  function move(index: number, { time, value }: Point): void {
    onmove(index === 0 ? [time, value, handles[2], handles[3]] : [handles[0], handles[1], time, value]);
  }

  /**
   * Moves a handle to the pointer.
   *
   * @param index - Its position.
   * @param event - Has the place of the pointer.
   */
  function follow(index: number, event: PointerEvent): void {
    const { left, top, width, height } = plane.getBoundingClientRect();
    move(index, toPoint(frame, (event.clientX - left) / width, (event.clientY - top) / height));
  }

  /** Ends the dragging. */
  function letGo(): void {
    if (dragged === undefined) return;
    dragged = undefined;
    onend();
  }

  /**
   * Moves a handle with the keyboard.
   *
   * @param index - Its position.
   * @param event - Has the key.
   */
  function step(index: number, event: KeyboardEvent): void {
    const direction = DIRECTIONS[event.key];
    const point = points[index];
    if (!direction || !point) return;
    event.preventDefault();
    const size = event.shiftKey ? LARGE_STEP : STEP;
    move(
      index,
      limitPoint(frame, { time: point.time + direction.time * size, value: point.value + direction.value * size }),
    );
  }
</script>

<svelte:window
  onpointermove={(event: PointerEvent) => {
    if (dragged !== undefined) follow(dragged, event);
  }}
  onpointerup={letGo}
  onpointercancel={letGo}
/>

<div class="plane" bind:this={plane}>
  <svg aria-hidden="true">
    {#each points as { name, anchor, time, value } (name)}
      <line x1={toLeft(anchor.time)} y1={toTop(frame, anchor.value)} x2={toLeft(time)} y2={toTop(frame, value)} />
    {/each}
  </svg>
  <span class="unseen" id={`${id}-help`}>Arrow keys move it. With Shift, the steps are larger.</span>
  {#each points as { name, time, value }, index (name)}
    <button
      type="button"
      class={{ dragged: dragged === index }}
      style:left={toLeft(time)}
      style:top={toTop(frame, value)}
      aria-label={`${name}, time ${time}, value ${value}`}
      aria-describedby={`${id}-help`}
      onpointerdown={(event) => {
        if (event.button !== 0) return;
        // The cursor keeps its form, also when it is faster than the handle
        event.currentTarget.setPointerCapture(event.pointerId);
        dragged = index;
      }}
      onkeydown={(event) => {
        step(index, event);
      }}
      onkeyup={(event) => {
        if (event.key in DIRECTIONS) onend();
      }}
      onblur={onend}
    ></button>
  {/each}
</div>

<style>
  .plane {
    position: absolute;
    inset: 0;
  }

  svg {
    position: absolute;
    width: 100%;
    height: 100%;
  }

  line {
    stroke: var(--control-rule);
    stroke-dasharray: 4 4;
  }

  /* The space around the round mark belongs to the button, so that it is easy to hit */
  button {
    position: absolute;
    display: grid;
    place-items: center;
    width: var(--space-6);
    height: var(--space-6);
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: none;
    cursor: grab;
    transform: translate(-50%, -50%);
    touch-action: none;
  }

  button::before {
    width: var(--space-4);
    height: var(--space-4);
    border: 2px solid var(--action);
    border-radius: 50%;
    background: var(--paper);
    content: "";
  }

  button:hover::before {
    background: var(--selected);
  }

  .dragged {
    cursor: grabbing;
  }

  .dragged::before {
    background: var(--action);
  }
</style>
