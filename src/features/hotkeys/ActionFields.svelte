<!-- What a hotkey does: a command of komorebi, own code, or something else for each program. -->
<script lang="ts">
  import type { HotkeyAction } from "../../backend/generated/HotkeyAction";
  import type { HotkeyProgram } from "../../backend/generated/HotkeyProgram";
  import type { NewHotkeyAction } from "../../backend/generated/NewHotkeyAction";
  import Choices from "../../components/Choices.svelte";
  import FieldProblem from "../../components/FieldProblem.svelte";
  import { PROGRAMS } from "../../hotkeys/programs";
  import type { KomorebiCommands } from "../../state/komorebi-commands.svelte";
  import CodeField from "./CodeField.svelte";
  import CommandFields from "./CommandFields.svelte";

  /** What the fields need. */
  interface Props {
    /** Knows the commands of komorebi. */
    commands: KomorebiCommands;
    /** The program that runs it. */
    program: HotkeyProgram;
    /** What it does now. A new hotkey does nothing yet. */
    action?: HotkeyAction | undefined;
    /** Why the last change isn't possible, as a sentence for the user. */
    problem?: string | undefined;
    /** Called with something else that it should do, or with nothing while that isn't finished. */
    onchange: (action: NewHotkeyAction | undefined) => void;
  }

  /** The kinds that can be chosen. */
  type Kind = "likeNext" | "command" | "code" | "perProgram";

  /** Shows how to write something else for each program. */
  const PER_PROGRAM_EXAMPLE = "Default : komorebic toggle-float\nFirefox : Ignore";

  const { commands, program, action, problem, onchange }: Props = $props();
  const id = $props.id();
  const now = $derived<Kind>(!action || action.kind === "function" ? "command" : action.kind);

  /** Another kind that was chosen and has no content yet, and what the hotkey did then. */
  let wanted = $state.raw<{ kind: Kind; instead: HotkeyAction | undefined }>();
  const kind = $derived(wanted?.instead === action ? (wanted?.kind ?? now) : now);

  const choices = $derived([
    ...(now === "likeNext" ? [{ name: "likeNext" as const, text: "The same as the next one" }] : []),
    { name: "command" as const, text: "komorebi command" },
    { name: "code" as const, text: "Own code" },
    ...(PROGRAMS[program].hasPerProgram ? [{ name: "perProgram" as const, text: "By program" }] : []),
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
    {#if problem}<FieldProblem {id} text={problem} />{/if}
  {:else if kind === "code"}
    <CodeField
      name="Code"
      text={action?.kind === "code" ? action.code : ""}
      example={PROGRAMS[program].example}
      {problem}
      onchange={(code: string) => {
        onchange({ kind: "code", code });
      }}
    />
  {:else if kind === "perProgram"}
    <p>
      One line for each program: its name as the Task Manager shows it, a colon and a command. “Default” is for all
      others. “Ignore” leaves the keys to the program. whkd reads these hotkeys only at the top of the file, so this one
      moves there.
    </p>
    <CodeField
      name="Programs"
      text={action?.kind === "perProgram" ? action.lines : ""}
      example={PER_PROGRAM_EXAMPLE}
      {problem}
      onchange={(lines: string) => {
        onchange({ kind: "perProgram", lines });
      }}
    />
  {/if}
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

  p {
    max-width: var(--line-length);
    color: var(--text-muted);
  }
</style>
