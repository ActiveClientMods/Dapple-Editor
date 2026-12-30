<!-- A button that turns into the fields of a new hotkey. It only gets into the script with keys and something to do. -->
<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import type { HotkeyName } from "../../backend/generated/HotkeyName";
  import type { NewHotkeyAction } from "../../backend/generated/NewHotkeyAction";
  import Button from "../../components/Button.svelte";
  import Notice from "../../components/Notice.svelte";
  import type { Hotkeys } from "../../state/hotkeys.svelte";
  import ActionFields from "./ActionFields.svelte";
  import KeysField from "./KeysField.svelte";

  /** What it needs. */
  interface Props {
    /** Changes the script. */
    hotkeys: Hotkeys;
    /** The hotkey that it follows. Without one, it is the first of the script. */
    after: HotkeyName | null;
    /** What it is added to, for screen readers. */
    place: string;
  }

  const { hotkeys, after, place }: Props = $props();
  const id = $props.id();
  let isOpen = $state(false);
  let keys = $state("");

  /** What it should do, as soon as that is finished. */
  let action = $state.raw<NewHotkeyAction>();

  /** The last one that was finished. The fields start from it. */
  let shown = $state.raw<NewHotkeyAction>();
  let problem = $state<string>();

  /** Shows the button again and forgets what was written. */
  function close(): void {
    isOpen = false;
    keys = "";
    action = undefined;
    shown = undefined;
    problem = undefined;
  }

  /** Adds the hotkey, or says why that isn't possible. */
  async function add(): Promise<void> {
    const wanted = action;
    if (!wanted) return;
    problem = await hotkeys.script.tryEdit(() => ({ kind: "add", after, keys, action: wanted }));
    if (problem === undefined) close();
  }
</script>

{#if isOpen}
  <div class="new" role="group" aria-label={`New hotkey in ${place}`}>
    <div class="part">
      <span class="name" id={`${id}-keys`}>Keys</span>
      <KeysField
        backend={hotkeys.backend}
        {keys}
        labelledby={`${id}-keys`}
        oninput={(text: string) => {
          keys = text;
          problem = undefined;
        }}
        onchange={(text: string) => {
          keys = text;
          problem = undefined;
          return Promise.resolve(undefined);
        }}
      />
    </div>
    <div class="part">
      <span class="name">Action</span>
      <ActionFields
        commands={hotkeys.commands}
        program={hotkeys.program}
        action={shown}
        onchange={(next: NewHotkeyAction | undefined) => {
          action = next;
          shown = next ?? shown;
          problem = undefined;
        }}
      />
    </div>
    {#if problem}<Notice text={problem} />{/if}
    <div class="buttons">
      <Button isDisabled={keys.trim() === "" || !action} onclick={() => void add()}>Add</Button>
      <Button onclick={close}>Cancel</Button>
    </div>
  </div>
{:else}
  <div>
    <Button
      icon={Plus}
      label={`Add hotkey to ${place}`}
      onclick={() => {
        isOpen = true;
      }}
    >
      Add hotkey
    </Button>
  </div>
{/if}

<style>
  .new {
    display: grid;
    gap: var(--space-4);
    padding: var(--space-4);
    border: 1px solid var(--rule);
    border-radius: var(--radius);
    background: var(--sheet);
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

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
