<!-- A command of komorebi and what it needs. It is only passed on when nothing is missing. -->
<script lang="ts">
  import type { ArgumentInfo } from "../../backend/generated/ArgumentInfo";
  import Notice from "../../components/Notice.svelte";
  import Select from "../../components/Select.svelte";
  import TextField from "../../components/TextField.svelte";
  import {
    missingArgument,
    nameArgument,
    readCommand,
    type SplitCommand,
    splitCommand,
    startCommand,
    writeCommand,
  } from "../../hotkeys/command-line";
  import type { KomorebiCommands } from "../../state/komorebi-commands.svelte";
  import CommandPicker from "./CommandPicker.svelte";

  /** What the fields need. */
  interface Props {
    /** Knows the commands. */
    commands: KomorebiCommands;
    /** The command as one line. It is empty if there is none yet. */
    command: string;
    /** Called with a finished command, or with nothing while something is missing. */
    onchange: (command: string | undefined) => void;
  }

  const { commands, command, onchange }: Props = $props();
  const id = $props.id();

  /** What is in the fields but can't be used yet, and which command it should replace. */
  let unfinished = $state.raw<{ replaces: string; command: SplitCommand }>();
  const own = $derived(unfinished?.replaces === command ? unfinished.command : undefined);
  const name = $derived(own?.name ?? readCommand(command).name);
  const needs = $derived(commands.needsOf(name));
  const shown = $derived(own ?? splitCommand(command, needs ?? []));
  const missing = $derived(missingArgument(shown, needs ?? []));
  const description = $derived(commands.all.find((one) => one.name === name)?.description);

  $effect(() => {
    if (name !== "") void commands.describe(name);
  });

  /**
   * Passes a command on, or waits for what is missing.
   *
   * @param next - The command.
   * @param info - What it needs.
   */
  function use(next: SplitCommand, info: readonly ArgumentInfo[]): void {
    const isFinished = missingArgument(next, info) === undefined;
    unfinished = isFinished ? undefined : { replaces: command, command: next };
    onchange(isFinished ? writeCommand(next) : undefined);
  }

  /**
   * Starts with another command.
   *
   * @param next - Its name.
   */
  async function pick(next: string): Promise<void> {
    const info = await commands.describe(next);
    use(splitCommand(startCommand(next, info), info), info);
  }

  /**
   * Changes a value.
   *
   * @param position - Its position.
   * @param value - The new value.
   */
  function change(position: number, value: string): void {
    use({ ...shown, values: shown.values.with(position, value) }, needs ?? []);
  }

  /**
   * The value of an argument.
   *
   * @param position - Its position.
   * @returns The value. It is empty if there is none.
   */
  function valueAt(position: number): string {
    return shown.values[position] ?? "";
  }

  /**
   * The choices for an argument.
   *
   * @param argument - The argument.
   * @returns Its values. One that isn't needed can also be left out.
   */
  function optionsOf({ values, isOptional }: ArgumentInfo): string[] {
    return isOptional ? ["", ...values] : [...values];
  }
</script>

<div class="fields">
  <div class="part command">
    <span class="name" id={`${id}-command`}>Command</span>
    <CommandPicker
      commands={commands.all}
      {name}
      labelledby={`${id}-command`}
      onpick={(next: string) => void pick(next)}
    />
  </div>
  {#each needs ?? [] as argument, position (`${name} ${position}`)}
    <div class="part">
      <span class="name" id={`${id}-${position}`}>{nameArgument(argument.name)}</span>
      {#if argument.values.length > 0}
        <Select
          options={optionsOf(argument).map((text) => ({ text: text || "Not set" }))}
          chosen={optionsOf(argument).indexOf(valueAt(position))}
          otherwise={valueAt(position) || "Not set"}
          labelledby={`${id}-${position}`}
          onchange={(chosen: number) => {
            change(position, optionsOf(argument)[chosen] ?? "");
          }}
        />
      {:else}
        <TextField
          value={valueAt(position)}
          placeholder={argument.isOptional ? "Not set" : "Needed"}
          labelledby={`${id}-${position}`}
          onchange={(text: string) => {
            change(position, text.trim());
          }}
        />
      {/if}
    </div>
  {/each}
  {#if shown.others !== ""}
    <div class="part">
      <span class="name" id={`${id}-others`}>Options</span>
      <TextField
        value={shown.others}
        isFile
        labelledby={`${id}-others`}
        onchange={(others: string) => {
          use({ ...shown, others }, needs ?? []);
        }}
      />
    </div>
  {/if}
</div>
{#if missing && name !== ""}
  <Notice kind="warning" text={`“${nameArgument(missing.name)}” is missing. The command needs it.`} />
{:else if description}
  <p>{description}</p>
{/if}

<style>
  .fields {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-3);
  }

  .part {
    display: grid;
    align-content: start;
    flex: 0 1 var(--field);
    gap: var(--space-1);
    min-width: 0;
  }

  /* Some names of commands are long */
  .command {
    flex-basis: 18rem;
  }

  .name,
  p {
    color: var(--text-muted);
    font: var(--type-small);
  }

  p {
    max-width: var(--line-length);
    /* As high as a warning in its place */
    min-height: 1.25rem;
  }
</style>
