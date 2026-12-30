/** Knows whether the window itself made a mistake that nothing in it handled. The log has the details. */
export class Mistakes {
  /** Whether there was one that the user hasn't put away yet. */
  isOpen = $state(false);

  /** Hears of a mistake. */
  notice(): void {
    this.isOpen = true;
  }

  /** The user has read it. */
  putAway(): void {
    this.isOpen = false;
  }
}
