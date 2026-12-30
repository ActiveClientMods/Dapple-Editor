<!-- The keys of a hotkey, written or pressed. -->
<script lang="ts">
  import Keyboard from "@lucide/svelte/icons/keyboard";
  import type { HotkeyBackend } from "../../backend/hotkey-backend";
  import { describeFailure } from "../../backend/describe-failure";
  import Button from "../../components/Button.svelte";
  import Steady from "../../components/Steady.svelte";
  import TextField from "../../components/TextField.svelte";

  /** What the field needs. */
  interface Props {
    /** Records keys. */
    backend: Pick<HotkeyBackend, "recordKeys" | "stopRecording">;
    /** The keys as a text. */
    keys: string;
    /** The id of the element with its name. */
    labelledby: string;
    /** Called with the text while it is written. */
    oninput?: (keys: string) => void;
    /** Uses other keys. The answer is why that isn't possible, or nothing if it is. */
    onchange: (keys: string) => Promise<string | undefined>;
  }

  const { backend, keys, labelledby, oninput, onchange }: Props = $props();
  let input: HTMLInputElement | undefined;
  let isRecording = $state(false);

  /** Why the text in the field isn't used, together with the keys that were there before. */
  let refused = $state.raw<{ reason: string; keys: string }>();
  // Other keys from outside, for example after undoing, make the old reason pointless
  const problem = $derived(refused?.keys === keys ? refused.reason : undefined);

  /**
   * Uses other keys. The field then shows them as Dapple writes them.
   *
   * @param text - The keys.
   */
  async function use(text: string): Promise<void> {
    const reason = await onchange(text);
    refused = reason === undefined ? undefined : { reason, keys };
    if (input && reason === undefined) input.value = keys;
  }

  /** Uses the keys that the user presses next. If they press none, all stays as it is. */
  async function record(): Promise<void> {
    refused = undefined;
    isRecording = true;
    try {
      const recorded = await backend.recordKeys();
      if (recorded !== null) await use(recorded);
    } catch (error) {
      refused = { reason: describeFailure(error), keys };
    } finally {
      isRecording = false;
    }
  }

  $effect(() => () => {
    if (isRecording) void backend.stopRecording();
  });
</script>

<div>
  <!-- The field stays below, so that a wrong text and its reason are still there afterwards -->
  <span class="field">
    <span class={{ covered: isRecording }}>
      <TextField
        value={keys}
        placeholder="Alt + H"
        {labelledby}
        {problem}
        attachment={(element: HTMLInputElement) => {
          input = element;
        }}
        oninput={(text: string) => {
          refused = undefined;
          oninput?.(text);
        }}
        onchange={(text: string) => void use(text)}
      />
    </span>
    <!-- It is always there, as screen readers only read what appears in something they already know -->
    <span role="status" class={{ waiting: isRecording }}>{isRecording ? "Press the keys now" : ""}</span>
  </span>
  <Button
    icon={Keyboard}
    onclick={() => {
      void (isRecording ? backend.stopRecording() : record());
    }}
  >
    <Steady text={isRecording ? "Cancel" : "Record"} longest="Record" />
  </Button>
</div>

<style>
  div {
    display: flex;
    gap: var(--space-2);
    min-width: 0;
  }

  .field {
    display: grid;
    flex: 0 1 var(--field);
    --problem-side: span-right;
    min-width: 0;
  }

  .field > * {
    grid-area: 1 / 1;
  }

  .field > :first-child {
    display: grid;
  }

  .covered {
    visibility: hidden;
  }

  .waiting {
    display: grid;
    align-items: center;
    padding: 0 var(--space-3);
    border: 1px solid var(--action);
    border-radius: var(--radius);
    background: var(--selected);
  }
</style>
