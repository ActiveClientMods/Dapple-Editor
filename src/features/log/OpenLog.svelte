<!-- A button that opens the log file. When that fails, it says why. -->
<script lang="ts">
  import { describeFailure } from "../../backend/describe-failure";
  import Button from "../../components/Button.svelte";
  import Notice from "../../components/Notice.svelte";

  /** What it needs. */
  interface Props {
    /** Opens the log file. */
    openLog: () => Promise<void>;
  }

  const { openLog }: Props = $props();
  let failure = $state<string>();

  /** Opens the log file and keeps the reason when that fails. */
  async function open(): Promise<void> {
    failure = undefined;
    try {
      await openLog();
    } catch (error) {
      failure = describeFailure(error);
    }
  }
</script>

{#if failure}<Notice text={failure} />{/if}
<Button onclick={() => void open()}>Open log</Button>
