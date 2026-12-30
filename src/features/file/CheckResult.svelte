<!-- What a check of the whole file found. Each finding leads to its line. -->
<script lang="ts">
  import CircleAlert from "@lucide/svelte/icons/circle-alert";
  import CircleCheck from "@lucide/svelte/icons/circle-check";
  import TriangleAlert from "@lucide/svelte/icons/triangle-alert";
  import type { FileCheck } from "../../backend/generated/FileCheck";
  import Sheet from "../../components/Sheet.svelte";

  /** What it needs. */
  interface Props {
    /** The result. */
    check: FileCheck;
    /** Called with a line that the user wants to see. */
    onselect: (line: number) => void;
  }

  const { check, onselect }: Props = $props();
  const problems = $derived(check.findings.filter(({ isProblem }) => isProblem).length);
  const hints = $derived(check.findings.length - problems);
  const counts = $derived(
    [
      { count: problems, word: "problem" },
      { count: hints, word: "hint" },
    ]
      .filter(({ count }) => count > 0)
      .map(({ count, word }) => `${count} ${word}${count === 1 ? "" : "s"}`)
      .join(" and "),
  );
</script>

<div class="result">
  <p role="status">
    {#if check.findings.length === 0}
      <CircleCheck size="1rem" aria-hidden="true" />
      <span>Everything in the file fits komorebi {check.version}.</span>
    {:else}
      <span>{counts}. komorebi {check.version} says what is allowed.</span>
    {/if}
  </p>
  {#if check.findings.length > 0}
    <Sheet>
      <ul aria-label="Findings">
        {#each check.findings as { line, place, message, isProblem }, index (index)}
          <li>
            <button
              type="button"
              onclick={() => {
                onselect(line);
              }}
            >
              <span class={isProblem ? "problem" : "hint"}>
                {#if isProblem}<CircleAlert size="1rem" aria-label="Problem" />
                {:else}<TriangleAlert size="1rem" aria-label="Hint" />{/if}
              </span>
              <span class="line">Line {line}</span>
              <span class="what">
                {#if place}<code>{place}</code>{/if}
                {message}
              </span>
            </button>
          </li>
        {/each}
      </ul>
    </Sheet>
  {/if}
</div>

<style>
  .result {
    display: grid;
    flex-shrink: 0;
    gap: var(--space-2);
  }

  p {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-muted);
  }

  p > :global(svg) {
    flex-shrink: 0;
    color: var(--action);
  }

  /* The text of the file has to stay in sight */
  ul {
    overflow: auto;
    max-height: 10rem;
  }

  li + li {
    border-block-start: 1px solid var(--rule);
  }

  button {
    display: flex;
    align-items: baseline;
    gap: var(--space-3);
    width: 100%;
    padding: var(--space-2) var(--space-4);
    border: 0;
    background: none;
    color: var(--text);
    font: var(--type-body);
    text-align: start;
  }

  button:hover {
    background: var(--hover);
  }

  button:focus-visible {
    outline-offset: -2px;
  }

  .problem,
  .hint {
    align-self: start;
    height: 1.25rem;
    padding-block-start: 0.125rem;
  }

  .problem {
    color: var(--danger);
  }

  .hint {
    color: var(--warning);
  }

  .line {
    flex: 0 0 4rem;
    color: var(--text-muted);
  }

  .what {
    min-width: 0;
    overflow-wrap: anywhere;
  }
</style>
