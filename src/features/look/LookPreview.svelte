<!-- How komorebi will draw borders, tabs and transparency, for whatever has the focus. -->
<script lang="ts">
  import { untrack } from "svelte";
  import Choices from "../../components/Choices.svelte";
  import Pictured from "../../components/Pictured.svelte";
  import { type Focus, FOCUSES, readLook, visibleWidth } from "../../settings/look";
  import type { Editor } from "../../state/editor.svelte";
  import DesktopPicture from "./DesktopPicture.svelte";

  /** What the preview needs. */
  interface Props {
    /** Has the settings. */
    editor: Editor;
    /** What has the focus at first. */
    start: Focus;
  }

  /** The words for what has the focus. */
  const NAMES: Readonly<Record<Focus, string>> = {
    single: "Window",
    stack: "Stack",
    monocle: "Monocle",
    floating: "Floating",
  };

  const { editor, start }: Props = $props();
  let focus = $state<Focus>(untrack(() => start));
  const look = $derived(readLook(editor.whole, editor.settings));
  /** What the picture can't show. */
  const notes = $derived.by(() => {
    const found = look.hasUnknownColours
      ? ["komorebi doesn't tell the colours of this theme, so borders and tabs are grey here."]
      : [];
    if (!look.border) found.push("Borders are off.");
    else if (look.border.isThin) {
      found.push(
        look.areBordersOff
          ? "Borders are off, but Windows still draws its thin line. Set the implementation to “Komorebi” to have none."
          : "The line of Windows is always one pixel wide. The width and the offset only make space around each window.",
      );
    } else if (visibleWidth(look.border) === 0) found.push("With this width and offset, no border can be seen.");
    return found;
  });
</script>

<div class="preview" role="group" aria-label="Preview">
  <Pictured {notes}><DesktopPicture {look} {focus} /></Pictured>
  <Choices
    legend="Focus"
    choices={FOCUSES.map((name) => ({ name, text: NAMES[name] }))}
    chosen={focus}
    onchange={(name: Focus) => {
      focus = name;
    }}
  />
</div>

<style>
  .preview {
    display: grid;
    gap: var(--space-2);
    min-width: 0;
  }
</style>
