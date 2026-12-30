<!--
  The two arrows in a field for a number. Holding one goes on. The arrow keys of the field do the same, so screen
  readers and the keyboard leave these out.
-->
<script lang="ts">
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import ChevronUp from "@lucide/svelte/icons/chevron-up";
  import { onDestroy } from "svelte";

  /** What the arrows need. */
  interface Props {
    /** Called for each step with 1 or -1, and whether Shift asks for a large one. */
    onstep: (direction: 1 | -1, isLarge: boolean) => void;
    /** Called when the arrow is let go. */
    onend: () => void;
  }

  /** How long an arrow is held before it goes on by itself, in milliseconds. */
  const PATIENCE = 400;
  /** The time between two steps while it goes on. */
  const PAUSE = 60;

  const { onstep, onend }: Props = $props();
  let timer: ReturnType<typeof setTimeout> | undefined;

  /**
   * Takes the first step and goes on until the arrow is let go.
   *
   * @param event - The pointer.
   * @param direction - Up or down.
   */
  function start(event: PointerEvent, direction: 1 | -1): void {
    if (event.button !== 0) return;
    // Otherwise the field would lose the focus
    event.preventDefault();
    const goOn = (pause: number) => {
      onstep(direction, event.shiftKey);
      timer = setTimeout(goOn, pause, PAUSE);
    };
    goOn(PATIENCE);
  }

  /** Ends the steps. */
  function stop(): void {
    if (timer === undefined) return;
    clearTimeout(timer);
    timer = undefined;
    onend();
  }

  onDestroy(() => {
    clearTimeout(timer);
  });
</script>

<!-- The pointer can be somewhere else when it is let go -->
<svelte:window onpointerup={stop} onpointercancel={stop} onblur={stop} />

<span aria-hidden="true">
  <button
    type="button"
    tabindex="-1"
    onpointerdown={(event) => {
      start(event, 1);
    }}
  >
    <ChevronUp size="0.75rem" />
  </button>
  <button
    type="button"
    tabindex="-1"
    onpointerdown={(event) => {
      start(event, -1);
    }}
  >
    <ChevronDown size="0.75rem" />
  </button>
</span>

<style>
  span {
    display: grid;
    flex-shrink: 0;
    grid-template-rows: 1fr 1fr;
    width: 1.5rem;
    border-inline-start: 1px solid var(--rule);
  }

  button {
    display: grid;
    place-items: center;
    min-height: 0;
    padding: 0;
    border: 0;
    background: none;
    color: var(--text-muted);
    cursor: default;
  }

  button + button {
    border-block-start: 1px solid var(--rule);
  }

  button:hover {
    background: var(--hover);
    color: var(--text);
  }

  button:active {
    background: var(--selected);
  }
</style>
