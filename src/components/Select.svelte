<!--
  Chooses one of several values. The open menu says what each of them means. The menu belongs to the window and
  has its look. A browser that can't do this shows its usual menu.
-->
<script lang="ts">
  import Check from "@lucide/svelte/icons/check";
  import ChevronDown from "@lucide/svelte/icons/chevron-down";

  /** One of the values. */
  interface Option {
    /** Its text. */
    text: string;
    /** What it means. */
    description?: string | undefined;
  }

  /** What the field needs. */
  interface Props {
    /** The values. */
    options: readonly Option[];
    /** The position of the chosen one. With -1, none of them is chosen. */
    chosen: number;
    /** What is shown when none is chosen. */
    otherwise?: string;
    /** The id of the element with its name. */
    labelledby: string;
    /** Called with the position of another value. */
    onchange: (position: number) => void;
  }

  const { options, chosen, otherwise = "Not set", labelledby, onchange }: Props = $props();
</script>

<span class="field">
  <select
    aria-labelledby={labelledby}
    value={chosen}
    onchange={(event) => {
      onchange(Number(event.currentTarget.value));
    }}
  >
    <!-- What the closed field shows -->
    <button type="button">
      <span class="chosen">{options[chosen]?.text ?? otherwise}</span>
      <ChevronDown size="1rem" aria-hidden="true" />
    </button>
    {#if chosen < 0}<option value={-1} disabled hidden>{otherwise}</option>{/if}
    {#each options as { text, description }, position (position)}
      <option value={position}>
        <span class="check"><Check size="1rem" aria-hidden="true" /></span>
        <span class="text">{text}</span>
        {#if description}<span class="description">{description}</span>{/if}
      </option>
    {/each}
  </select>
</span>

<style>
  .field {
    display: grid;
    flex: 1 1 auto;
    min-width: 0;
  }

  select,
  select::picker(select) {
    appearance: base-select;
  }

  select {
    display: flex;
    align-items: center;
    min-width: 7rem;
    height: var(--control);
    padding: 0 var(--space-2) 0 var(--space-3);
  }

  select:hover {
    border-color: var(--text-muted);
    background: var(--sheet);
  }

  select::picker-icon {
    display: none;
  }

  button {
    display: flex;
    flex: 1 1 auto;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    min-width: 0;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: var(--type-body);
    text-align: start;
  }

  .chosen {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  button > :global(svg) {
    flex-shrink: 0;
    color: var(--text-muted);
    transition: transform var(--fast) var(--ease);
  }

  select:open button > :global(svg) {
    transform: rotate(180deg);
  }

  select::picker(select) {
    min-width: anchor-size(width);
    max-width: 24rem;
    max-height: 22rem;
    margin-block: var(--space-1);
    padding: var(--space-1);
    border: 1px solid var(--rule);
    border-radius: var(--radius);
    background: var(--raised);
    box-shadow: var(--shadow);
    color: var(--text);
    opacity: 0;
    transition: opacity var(--fast) var(--ease);
  }

  select:open::picker(select) {
    opacity: 1;
  }

  @starting-style {
    select:open::picker(select) {
      opacity: 0;
    }
  }

  option {
    display: grid;
    grid-template-columns: 1rem minmax(0, 1fr);
    align-items: center;
    gap: 0 var(--space-2);
    padding: 0.375rem var(--space-2);
    border-radius: var(--radius-inner);
    cursor: pointer;
  }

  option::checkmark {
    display: none;
  }

  option:hover,
  option:focus-visible {
    background: var(--hover);
  }

  option:focus-visible {
    outline-offset: -2px;
  }

  .check {
    display: grid;
    visibility: hidden;
    color: var(--action);
  }

  option:checked .check {
    visibility: visible;
  }

  .description {
    grid-column: 2;
    color: var(--text-muted);
    font: var(--type-small);
    white-space: normal;
  }
</style>
