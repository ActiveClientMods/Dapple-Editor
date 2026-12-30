<!-- How komorebi animates windows. It only plays when someone asks for it. -->
<script lang="ts">
  import Play from "@lucide/svelte/icons/play";
  import Square from "@lucide/svelte/icons/square";
  import { onDestroy } from "svelte";
  import Button from "../../components/Button.svelte";
  import Choices from "../../components/Choices.svelte";
  import { ANIMATED, type Animated, readAnimation } from "../../settings/animation";
  import { readLook } from "../../settings/look";
  import { toWords } from "../../settings/words";
  import type { Editor } from "../../state/editor.svelte";
  import { Playback } from "../../state/playback.svelte";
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
  const { isOn, duration, rate, curve } = $derived(readAnimation(editor.whole, animated));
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

  onDestroy(() => {
    playback.stop();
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
    <Button icon={isPlaying ? Square : Play} isDisabled={!curve} onclick={toggle}>{isPlaying ? "Stop" : "Play"}</Button>
  </div>
  <MovingWindows {animated} progress={isOver ? 1 - progress : progress} opacity={look.fadedOpacity} />
  {#if curve}<CurvePicture {curve} frame={frameOf(curve)} time={playback.time} />{/if}
  {#if !isOn}
    <p>Animations for {animated} are off.</p>
  {:else if animated === "transparency" && !look.isTransparent}
    <p>Transparency is off, so there is nothing to fade.</p>
  {/if}
  {#if !curve}<p>Dapple doesn't know how komorebi draws this curve.</p>{/if}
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

  p {
    color: var(--text-muted);
  }
</style>
