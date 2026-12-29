import { getLogger } from "@logtape/logtape";
import { describeError } from "../log/describe-error";

/** What the user reads when the app itself made a mistake. */
const MISTAKE = "Dapple made a mistake. Try again, and open the log if it happens once more.";

/**
 * Turns what a call of the backend failed with into a sentence for the user.
 *
 * The Rust part answers with such a sentence. Anything else is a mistake in the app, which goes to
 * the log.
 *
 * @param failure - What was thrown.
 * @returns The sentence.
 */
export function describeFailure(failure: unknown): string {
  if (typeof failure === "string") return failure;
  getLogger(["window", "backend"]).error("A call failed: {error}", { error: describeError(failure) });
  return MISTAKE;
}
