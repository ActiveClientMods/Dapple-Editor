import { describeFailure } from "../backend/describe-failure";

/** Runs steps one after the other, so that no change overtakes another. */
export class Steps {
  /** The end of the last step. The next one waits for it. */
  #last: Promise<unknown> = Promise.resolve();

  /** How many steps of the user are running or waiting. */
  #count = $state(0);

  /** Why the last step of the user failed, as a sentence for them. */
  failure = $state<string>();

  /**
   * Whether something that the user asked for is still going on.
   *
   * @returns True until the last step is over.
   */
  get isBusy(): boolean {
    return this.#count > 0;
  }

  /**
   * Runs something the user asked for, and keeps the reason when it fails.
   *
   * @param step - The step.
   * @returns A promise that is done when the step is over.
   */
  async run(step: () => Promise<void>): Promise<void> {
    this.#count++;
    try {
      await this.queue(async () => {
        this.failure = undefined;
        await step();
      });
    } catch (error) {
      this.failure = describeFailure(error);
    } finally {
      this.#count--;
    }
  }

  /**
   * Runs something the user didn't ask for. It waits like all others, but what the user reads about
   * their own steps stays as it is.
   *
   * @param step - The step.
   * @returns What the step returns. It fails when the step does.
   */
  queue<Result>(step: () => Promise<Result>): Promise<Result> {
    const done = this.#last.then(step);
    this.#last = done.catch(() => undefined);
    return done;
  }
}
