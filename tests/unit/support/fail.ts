/**
 * Fails as the Rust part does, with a sentence.
 *
 * @param reason - The sentence.
 * @returns A promise that rejects.
 */
export function fail(reason: string): Promise<never> {
  // eslint-disable-next-line @typescript-eslint/prefer-promise-reject-errors -- Tauri rejects with the text from Rust
  return Promise.reject(reason);
}
