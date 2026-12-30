<!-- One setting. How its row looks depends on what kind of value it has. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Setting } from "../../backend/generated/Setting";
  import type { SettingsPath } from "../../settings/values";
  import type { Editor } from "../../state/editor.svelte";
  import FoldedRow from "./FoldedRow.svelte";
  import PlainRow from "./PlainRow.svelte";
  import VariantRow from "./VariantRow.svelte";

  /** What the row needs. */
  interface Props {
    /** Changes the settings. */
    editor: Editor;
    /** The way to the setting. */
    path: SettingsPath;
    /** The setting. */
    setting: Setting;
    /** A field instead of the usual one. It gets the id of the element with the name. */
    own?: Snippet<[string]> | undefined;
  }

  /** Kinds that hold others or a list. */
  const HOLDING = ["list", "map", "group"];

  const { editor, path, setting, own }: Props = $props();
</script>

{#if setting.kind.kind === "variants"}
  <VariantRow {editor} {path} {setting} />
{:else if HOLDING.includes(setting.kind.kind)}
  <FoldedRow {editor} {path} {setting} {own} />
{:else}
  <PlainRow {editor} {path} {setting} {own} />
{/if}
