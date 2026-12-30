<!-- How komorebi animates windows. It only plays when someone asks for it. -->
<script lang="ts">
  import Play from "@lucide/svelte/icons/play";
  import Square from "@lucide/svelte/icons/square";
  import { onDestroy } from "svelte";
  import Button from "../../components/Button.svelte";
  import Choices from "../../components/Choices.svelte";
  import Pictured from "../../components/Pictured.svelte";
  import Steady from "../../components/Steady.svelte";
  import { ANIMATED, type Animated, readAnimation } from "../../settings/animation";
  import { type Handles, ownCurve } from "../../settings/curves";
  import { readLook } from "../../settings/look";
  import { toWords } from "../../settings/words";
  import type { Editor } from "../../state/editor.svelte";
  import { Playback } from "../../state/playback.svelte";
  import CurveHandles from "./CurveHandles.svelte";
  import CurvePicture from "./CurvePicture.svelte";
  import MovingWindows from "./MovingWindows.svelte";
  import { frameOf } from "./plot";

  /** What the preview needs. */
  interface Props {
    /** Has the settings. */
    editor: Editor;
  }

  const { editor }: Props = $props();
  const playback = new Playback((callback) => requestAnimationFrame(callback));
  let animated = $state<Animated>("movement");
  /** Whether the windows are where the last animation left them. The next one brings them back. */
  let isOver = $state(false);
  /** Handles that someone moves right now, and where they were before. */
  let moving = $state.raw<{ from: Handles; to: Handles }>();
  /** The handles that were put into the file last. */
  let kept: Handles | undefined;
  const {
    isOn,
    duration,
    rate,
    handles: saved,
    curve: savedCurve,
    stylePath,
  } = $derived(readAnimation(editor.whole, animated));
  // Another curve from outside, for example after undoing, takes the place of the moved one
  const handles = $derived(moving && moving.from === saved ? moving.to : saved);
  const curve = $derived(handles ? ownCurve(handles) : savedCurve);
  const frame = $derived(savedCurve ? frameOf(savedCurve, saved) : undefined);
  const look = $derived(readLook(editor.whole, editor.settings));
  const progress = $derived(playback.time === undefined ? 0 : (curve?.(playback.time) ?? 0));

  const isPlaying = $derived(playback.time !== undefined);

  /** Plays the animation, or stops it. */
  function toggle(): void {
    if (isPlaying) {
      playback.stop();
      return;
    }
    playback.play({ duration, rate }, () => {
      isOver = !isOver;
    });
  }

  /** Puts the moved handles into the file, as one change. It can be called again before the file has them. */
  function keepHandles(): void {
    if (!handles || handles === saved || handles === kept) return;
    kept = handles;
    editor.set(stylePath, [...handles]);
  }

  onDestroy(() => {
    playback.stop();
  });

  /** What the picture can't show. */
  const notes = $derived.by(() => {
    const found = curve ? [] : ["Dapple doesn't know how komorebi draws this curve."];
    if (!isOn) found.push(`Animations for ${animated} are off.`);
    else if (animated === "transparency" && !look.isTransparent) {
      found.push("Transparency is off, so there is nothing to fade.");
    }
    return found;
  });
</script>

<div class="preview" role="group" aria-label="Preview">
  <div class="controls">
    <Choices
      legend="Show"
      choices={ANIMATED.map((name) => ({ name, text: toWords(name) }))}
      chosen={animated}
      onchange={(name: Animated) => {
        playback.stop();
        isOver = false;
        animated = name;
      }}
    />
    <Button icon={isPlaying ? Square : Play} isDisabled={!curve} onclick={toggle}>
      <Steady text={isPlaying ? "Stop" : "Play"} longest="Stop" />
    </Button>
  </div>
  <Pictured {notes}>
    <MovingWindows {animated} progress={isOver ? 1 - progress : progress} opacity={look.fadedOpacity} />
  </Pictured>
  {#if curve && frame}
    <CurvePicture {curve} {frame} time={playback.time}>
      {#if saved && handles}
        <CurveHandles
          {handles}
          {frame}
          onmove={(to: Handles) => {
            moving = { from: saved, to };
          }}
          onend={keepHandles}
        />
      {/if}
    </CurvePicture>
  {/if}
</div>

<style>
  .preview {
    display: grid;
    gap: var(--space-2);
    min-width: 0;
  }

  .controls {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }
</style>
