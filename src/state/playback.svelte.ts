/** Asks for a call before the next picture on the screen, with the time in milliseconds. */
export type NextPicture = (callback: (now: number) => void) => void;

/** How long an animation runs, and how smoothly. */
interface Length {
  /** Its time in milliseconds. */
  readonly duration: number;
  /** How many pictures a second has. */
  readonly rate: number;
}

/** Plays one animation at a time. */
export class Playback {
  /** Waits for the next picture. */
  readonly #next: NextPicture;

  /** Counts what was started and stopped, so that an old animation notices that it is over. */
  #run = 0;

  /** How much of the time is over, from 0 to 1. Without an animation, there is none. */
  time = $state<number>();

  /**
   * Prepares to play.
   *
   * @param next - Waits for the next picture.
   */
  constructor(next: NextPicture) {
    this.#next = next;
  }

  /**
   * Starts an animation from its beginning.
   *
   * @param length - How long it runs.
   * @param onend - Called when it is over, but not if it was stopped.
   */
  play({ duration, rate }: Length, onend: () => void): void {
    this.#run += 1;
    const run = this.#run;
    let start: number | undefined;
    const step = (now: number) => {
      if (run !== this.#run) return;
      start ??= now;
      const elapsed = now - start;
      if (elapsed >= duration) {
        this.stop();
        onend();
        return;
      }
      // Like komorebi, it only shows as many pictures as the settings say
      const picture = 1000 / rate;
      this.time = (Math.floor(elapsed / picture) * picture) / duration;
      this.#next(step);
    };
    this.time = 0;
    this.#next(step);
  }

  /** Ends the animation. */
  stop(): void {
    this.#run += 1;
    this.time = undefined;
  }
}
