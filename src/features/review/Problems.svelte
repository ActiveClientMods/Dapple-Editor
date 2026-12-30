<!-- Values that komorebi would refuse. Only those that came with a change stop saving. -->
<script lang="ts">
  import type { FoundProblem } from "../../backend/generated/FoundProblem";
  import Button from "../../components/Button.svelte";
  import Notice from "../../components/Notice.svelte";
  import Sheet from "../../components/Sheet.svelte";
  import { nameOf } from "../../settings/describe-change";
  import type { Place } from "../../state/place.svelte";

  /** What it needs. */
  interface Props {
    /** All problems. */
    problems: readonly FoundProblem[];
    /** The page that is shown. */
    place: Place;
  }

  const { problems, place }: Props = $props();
  const parts = $derived(
    [
      { title: "This stops saving", kind: "problem" as const, found: problems.filter(({ isNew }) => isNew) },
      {
        title: "This was in the file before and doesn't stop saving",
        kind: "warning" as const,
        found: problems.filter(({ isNew }) => !isNew),
      },
    ].filter(({ found }) => found.length > 0),
  );
</script>

{#each parts as { title, kind, found } (title)}
  <div>
    <h2>{title}</h2>
    <Sheet>
      <ul>
        {#each found as problem, index (index)}
          <li>
            <div class="what">
              <span class="name">{nameOf(problem.path)} <code>{problem.place}</code></span>
              <Notice {kind} text={problem.message} />
            </div>
            <Button
              label={`Show: ${nameOf(problem.path)}`}
              onclick={() => {
                place.show(problem.path);
              }}
            >
              Show
            </Button>
          </li>
        {/each}
      </ul>
    </Sheet>
  </div>
{/each}

<style>
  h2 {
    margin-block-end: var(--space-2);
    font: var(--type-heading);
  }

  li {
    display: flex;
    flex-wrap: wrap;
    align-items: start;
    justify-content: space-between;
    gap: var(--space-2) var(--space-4);
    padding: var(--space-3) var(--space-4);
  }

  li + li {
    border-block-start: 1px solid var(--rule);
  }

  .what {
    display: grid;
    flex: 1 1 14rem;
    gap: var(--space-1);
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .name {
    font: var(--type-control);
  }

  code {
    color: var(--text-muted);
  }
</style>
