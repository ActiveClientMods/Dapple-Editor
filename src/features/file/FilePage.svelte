<!-- The page with the text of the settings file. It checks the whole file and leads to what it finds. -->
<script lang="ts">
  import { untrack } from "svelte";
  import type { Backend } from "../../backend/backend";
  import type { SettingsFile } from "../../backend/generated/SettingsFile";
  import Button from "../../components/Button.svelte";
  import Fold from "../../components/Fold.svelte";
  import Notice from "../../components/Notice.svelte";
  import PageHeading from "../../components/PageHeading.svelte";
  import { AboutFile } from "../../state/about-file.svelte";
  import type { Descriptions } from "../../state/descriptions.svelte";
  import type { OpenFile } from "../../state/open-file.svelte";
  import type { Saving } from "../../state/saving.svelte";
  import Backups from "../backups/Backups.svelte";
  import OpenLog from "../log/OpenLog.svelte";
  import CheckResult from "./CheckResult.svelte";
  import FileText from "./FileText.svelte";

  /** What it needs. */
  interface Props {
    /** The Rust part of the app. */
    backend: Pick<Backend, "openLog" | "checkSettings" | "listBackups" | "compareWithBackup" | "deleteBackups">;
    /** The state of the settings file. */
    openFile: OpenFile;
    /** Restores an earlier version. */
    saving: Saving;
    /** The file that is open. */
    file: SettingsFile;
    /** What komorebi says about its settings, if the other pages need it and don't have it. */
    descriptions?: Descriptions;
  }

  const { backend, openFile, saving, file, descriptions }: Props = $props();
  const mistake = $derived(file.content.kind === "broken" ? file.content : undefined);
  const check = untrack(() => new AboutFile(openFile, () => backend.checkSettings()));
  const marks = $derived.by(() => {
    if (mistake) return new Map(mistake.line ? [[mistake.line, "problem" as const]] : []);
    const found = check.answer?.findings ?? [];
    // A line can have both. Then the problem counts
    const sorted = found.toSorted((one, other) => Number(one.isProblem) - Number(other.isProblem));
    return new Map(
      sorted.map(({ line, isProblem }) => [line, isProblem ? ("problem" as const) : ("warning" as const)]),
    );
  });
  /** The line that the user wants to see. */
  let chosen = $state.raw<{ line: number }>();
  const target = $derived(mistake?.line ? { line: mistake.line } : chosen);

  $effect(() => {
    // Without the descriptions, komorebi doesn't answer this either
    if (!descriptions) void check.load();
  });
</script>

<section>
  {#if mistake}
    <PageHeading title="The settings file has a mistake" summary="Dapple can edit it as soon as it is corrected." />
    <Notice text={mistake.message} />
  {:else}
    <PageHeading
      title="Settings file"
      summary="The text of your file with all changes. Dapple touches only what you edit."
    />
    {#if descriptions?.failure}
      <Notice text={descriptions.failure} />
      <div><Button look="primary" onclick={() => void descriptions.load()}>Try again</Button></div>
    {/if}
  {/if}
  <div class="actions">
    <Button look={mistake ? "primary" : "plain"} onclick={() => void openFile.openInEditor()}>Open in editor</Button>
    <Button onclick={() => void openFile.readAgain()}>Read again</Button>
    <Button onclick={() => void openFile.choose()}>Choose another file</Button>
    {#if mistake ?? descriptions}<OpenLog openLog={() => backend.openLog()} />{/if}
  </div>
  {#if mistake}
    <div class="backups">
      <Fold>
        {#snippet title()}Restore an earlier version{/snippet}
        <Backups {backend} {openFile} {saving} />
      </Fold>
    </div>
  {/if}
  {#if !mistake && !descriptions}
    {#if check.failure}
      <Notice text={check.failure} />
    {:else if check.answer}
      <CheckResult
        check={check.answer}
        onselect={(line: number) => {
          chosen = { line };
        }}
      />
    {:else}
      <!-- Holds the place of the result -->
      <p>Checking the file.</p>
    {/if}
  {/if}
  <FileText text={file.text} {marks} {target} />
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    height: 100%;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
