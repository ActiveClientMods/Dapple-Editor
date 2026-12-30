<!-- Takes changes back and brings them back, also with the usual keys. -->
<script lang="ts">
  import Redo2 from "@lucide/svelte/icons/redo-2";
  import Undo2 from "@lucide/svelte/icons/undo-2";
  import IconButton from "../../components/IconButton.svelte";
  import type { OpenFile } from "../../state/open-file.svelte";

  /** What the buttons need. */
  interface Props {
    /** The state of the file. */
    openFile: Pick<OpenFile, "canUndo" | "canRedo" | "undo" | "redo">;
  }

  const { openFile }: Props = $props();

  /**
   * Listens for Ctrl+Z, Ctrl+Y and Ctrl+Shift+Z. In a text that is not finished yet, they belong to
   * the text.
   *
   * @param event - The key.
   */
  function listen(event: KeyboardEvent): void {
    const { target } = event;
    const isText = target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement;
    if (!event.ctrlKey || event.altKey || isText) return;
    const key = event.key.toLowerCase();
    if (key !== "z" && key !== "y") return;
    event.preventDefault();
    void (key === "y" || event.shiftKey ? openFile.redo() : openFile.undo());
  }
</script>

<svelte:window onkeydown={listen} />

<div>
  <IconButton icon={Undo2} label="Undo (Ctrl+Z)" isDisabled={!openFile.canUndo} onclick={() => void openFile.undo()} />
  <IconButton icon={Redo2} label="Redo (Ctrl+Y)" isDisabled={!openFile.canRedo} onclick={() => void openFile.redo()} />
</div>

<style>
  div {
    display: flex;
  }
</style>
