<!-- A button that opens the log file. When that fails, it says why. -->
<script lang="ts">
  import { describeFailure } from "../../backend/describe-failure";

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

<div>
  {#if failure}<p role="alert">{failure}</p>{/if}
  <button type="button" onclick={open}>Open log</button>
</div>
