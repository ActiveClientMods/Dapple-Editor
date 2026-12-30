<!-- One hotkey: its keys and what it does. It opens to change both. -->
<script lang="ts">
  import X from "@lucide/svelte/icons/x";
  import type { HotkeyEdit } from "../../backend/generated/HotkeyEdit";
  import type { HotkeyView } from "../../backend/generated/HotkeyView";
  import type { NewHotkeyAction } from "../../backend/generated/NewHotkeyAction";
  import ChangeMark from "../../components/ChangeMark.svelte";
  import Fold from "../../components/Fold.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import Notice from "../../components/Notice.svelte";
  import type { Hotkeys } from "../../state/hotkeys.svelte";
  import ActionFields from "./ActionFields.svelte";
  import KeyCaps from "./KeyCaps.svelte";
  import KeysField from "./KeysField.svelte";

  /** What the row needs. */
  interface Props {
    /** Changes the script. */
    hotkeys: Hotkeys;
    /** The hotkey. */
    hotkey: HotkeyView;
  }

  const { hotkeys, hotkey }: Props = $props();
  const id = $props.id();
  const { script } = $derived(hotkeys);
  const action = $derived(hotkey.action);

  /** Why the last change of what it does isn't possible, and what it did then. */
  let refused = $state.raw<{ reason: string; hotkey: HotkeyView }>();

  /** What it does as one line. */
  const summary = $derived.by(() => {
    if (action.kind === "command") return { text: action.command, isFile: true };
    if (action.kind === "likeNext") return { text: "The same as the next one", isFile: false };
    if (action.kind === "function") return { text: "Calls the function below it", isFile: false };
    if (action.kind === "perProgram") return { text: "Different in each program", isFile: false };
    const lines = action.code.split("\n").map((line) => line.trim());
    const first = lines.find((line) => !/^[{}]?$/.test(line)) ?? "";
    const isMore = lines.filter((line) => !/^[{}]?$/.test(line)).length > 1;
    return { text: isMore ? `${first} …` : first, isFile: true };
  });

  /**
   * Lets it do something else.
   *
   * @param next - What it should do. Without anything, it isn't finished yet.
   */
  async function change(next: NewHotkeyAction | undefined): Promise<void> {
    refused = undefined;
    if (!next) return;
    const edit: HotkeyEdit = { kind: "setAction", hotkey: hotkey.name, action: next };
    const reason = await script.tryEdit(() => edit);
    if (reason !== undefined) refused = { reason, hotkey };
  }
</script>

<div class="row">
  {#if hotkey.isChanged}<ChangeMark />{/if}
  <div class="about">
    <Fold>
      {#snippet title()}
        <span class="title">
          <KeyCaps words={hotkey.words} />
          <span class="what">
            <span class={{ file: summary.isFile, other: !summary.isFile }}>{summary.text}</span>
            {#if hotkey.note}<span class="note">{hotkey.note}</span>{/if}
          </span>
        </span>
      {/snippet}
      <div class="fields">
        <div class="part">
          <span class="name" id={`${id}-keys`}>Keys</span>
          <KeysField
            backend={hotkeys.backend}
            keys={hotkey.text}
            labelledby={`${id}-keys`}
            onchange={(keys: string) => script.tryEdit(() => ({ kind: "setKeys", hotkey: hotkey.name, keys }))}
          />
        </div>
        <div class="part">
          <span class="name">Action</span>
          {#if action.kind === "function"}
            <p>It calls the function below it in the script. Change that in a text editor.</p>
          {:else}
            <ActionFields
              commands={hotkeys.commands}
              program={hotkeys.program}
              {action}
              problem={refused?.hotkey === hotkey ? refused.reason : undefined}
              onchange={(next: NewHotkeyAction | undefined) => void change(next)}
            />
          {/if}
        </div>
      </div>
    </Fold>
    {#if hotkey.takesCharacter}
      <Notice
        kind="warning"
        text="This key can't write its character any more, in no program. Add Ctrl, Alt, Shift or Win."
      />
    {/if}
  </div>
  <IconButton
    icon={X}
    label={`Remove ${hotkey.text}`}
    onclick={() => {
      void script.edit(() => ({ kind: "remove", hotkey: hotkey.name }));
    }}
  />
</div>

<style>
  .row {
    display: flex;
    align-items: start;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-2) var(--space-1) var(--space-4);
  }

  .row > :global(.mark) {
    margin-block-start: 0.75rem;
    align-self: start;
  }

  .about {
    display: grid;
    flex: 1 1 auto;
    align-content: center;
    grid-template-columns: minmax(0, 1fr);
    min-width: 0;
    min-height: var(--control);
  }

  .title {
    display: grid;
    flex: 1 1 auto;
    grid-template-columns: 13rem minmax(0, 1fr);
    align-items: center;
    gap: var(--space-1) var(--space-4);
    min-width: 0;
  }

  .what {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 var(--space-3);
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .file {
    font: var(--type-file);
  }

  .other,
  .note,
  p {
    color: var(--text-muted);
    font: var(--type-body);
  }

  .fields {
    display: grid;
    gap: var(--space-4);
    padding-block: var(--space-3);
  }

  .part {
    display: grid;
    gap: var(--space-1);
    min-width: 0;
  }

  .name {
    color: var(--text-muted);
    font: var(--type-small);
  }

  @container sheet (width < 32rem) {
    .title {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
