<!-- What a hotkey does: a command of komorebi, or own code. -->
<script lang="ts">
  import type { HotkeyAction } from "../../backend/generated/HotkeyAction";
  import type { NewHotkeyAction } from "../../backend/generated/NewHotkeyAction";
  import Choices from "../../components/Choices.svelte";
  import FieldProblem from "../../components/FieldProblem.svelte";
  import type { KomorebiCommands } from "../../state/komorebi-commands.svelte";
  import CommandFields from "./CommandFields.svelte";

  /** What the fields need. */
  interface Props {
    /** Knows the commands of komorebi. */
    commands: KomorebiCommands;
    /** What it does now. A new hotkey does nothing yet. */
    action?: HotkeyAction | undefined;
    /** Why the last change isn't possible, as a sentence for the user. */
    problem?: string | undefined;
    /** Called with something else that it should do, or with nothing while that isn't finished. */
    onchange: (action: NewHotkeyAction | undefined) => void;
  }

  /** The kinds that can be chosen. */
  type Kind = "likeNext" | "command" | "code";

  /** Shown while there is no code. */
  const EXAMPLE = 'Run("notepad.exe")';

  const { commands, action, problem, onchange }: Props = $props();
  const id = $props.id();
  const now = $derived<Kind>(!action || action.kind === "function" ? "command" : action.kind);

  /** Another kind that was chosen and has no content yet, and what the hotkey did then. */
  let wanted = $state.raw<{ kind: Kind; instead: HotkeyAction | undefined }>();
  const kind = $derived(wanted?.instead === action ? (wanted?.kind ?? now) : now);
  const code = $derived(action?.kind === "code" ? action.code : "");

  const choices = $derived([
    ...(now === "likeNext" ? [{ name: "likeNext" as const, text: "The same as the next one" }] : []),
    { name: "command" as const, text: "komorebi command" },
    { name: "code" as const, text: "Own code" },
  ]);
</script>

<div class="action">
  <Choices
    legend="What the hotkey does"
    isLegendHidden
    {choices}
    chosen={kind}
    onchange={(chosen: Kind) => {
      wanted = { kind: chosen, instead: action };
      onchange(undefined);
    }}
  />
  {#if kind === "command"}
    <CommandFields
      {commands}
      command={action?.kind === "command" ? action.command : ""}
      onchange={(command: string | undefined) => {
        onchange(command === undefined ? undefined : { kind: "command", command });
      }}
    />
  {:else if kind === "code"}
    <span class="unseen" id={`${id}-code`}>Code</span>
    <textarea
      rows={Math.min(Math.max(code.split("\n").length, 2), 16)}
      value={code}
      placeholder={EXAMPLE}
      spellcheck="false"
      aria-labelledby={`${id}-code`}
      aria-invalid={problem !== undefined}
      aria-describedby={problem === undefined ? undefined : `${id}-problem`}
      onchange={(event) => {
        onchange({ kind: "code", code: event.currentTarget.value });
      }}></textarea>
  {/if}
  {#if problem}<FieldProblem id={`${id}-problem`} text={problem} />{/if}
</div>

<style>
  .action {
    display: grid;
    gap: var(--space-2);
    min-width: 0;
    anchor-name: --field;
    anchor-scope: --field;
    --problem-side: span-right;
  }

  textarea {
    width: 100%;
    font: var(--type-file);
    resize: vertical;
    tab-size: 4;
  }
</style>
