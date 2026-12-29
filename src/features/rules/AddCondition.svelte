<!-- A button that turns into the fields of a new condition. -->
<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import Button from "../../components/Button.svelte";
  import type { Condition, ConditionChoices } from "../../settings/rules";
  import NewCondition from "./NewCondition.svelte";

  /** What it needs. */
  interface Props {
    /** The text of the button. */
    text: string;
    /** What komorebi allows. */
    choices: ConditionChoices;
    /** Called with the finished condition. */
    onadd: (condition: Condition) => void;
  }

  const { text, choices, onadd }: Props = $props();
  let isOpen = $state(false);

  /** Shows the button again. */
  function close(): void {
    isOpen = false;
  }
</script>

<div>
  {#if isOpen}
    <NewCondition
      {choices}
      onadd={(condition: Condition) => {
        onadd(condition);
        close();
      }}
      oncancel={close}
    />
  {:else}
    <Button
      icon={Plus}
      onclick={() => {
        isOpen = true;
      }}
    >
      {text}
    </Button>
  {/if}
</div>
