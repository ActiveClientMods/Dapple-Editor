import { describe, expect, test } from "bun:test";
import { Playback } from "../../../src/state/playback.svelte";

/** A screen that shows its next picture only when it is told to. */
class SlowScreen {
  /** Who waits for the next picture. */
  #waiting: ((now: number) => void)[] = [];

  /**
   * Waits for the next picture.
   *
   * @param callback - Called with it.
   */
  readonly next = (callback: (now: number) => void): void => {
    this.#waiting.push(callback);
  };

  /**
   * Shows a picture.
   *
   * @param now - The time in milliseconds.
   */
  show(now: number): void {
    const waiting = this.#waiting;
    this.#waiting = [];
    for (const callback of waiting) callback(now);
  }
}

describe("Given an animation that plays", () => {
  describe("When the time goes on", () => {
    test("Then it has as many pictures as asked for, and ends by itself", () => {
      const screen = new SlowScreen();
      const playback = new Playback(screen.next);
      let ends = 0;
      playback.play({ duration: 1000, rate: 10 }, () => (ends += 1));
      const seen = [5000, 5090, 5110, 5190, 5950].map((now) => {
        screen.show(now);
        return playback.time;
      });
      expect(seen).toEqual([0, 0, 0.1, 0.1, 0.9]);
      screen.show(6000);
      expect(playback.time).toBeUndefined();
      expect(ends).toBe(1);
    });
  });

  describe("When it is stopped or started again", () => {
    test("Then the old one doesn't go on", () => {
      const screen = new SlowScreen();
      const playback = new Playback(screen.next);
      let ends = 0;
      playback.play({ duration: 100, rate: 100 }, () => (ends += 1));
      screen.show(0);
      playback.stop();
      screen.show(50);
      expect(playback.time).toBeUndefined();
      playback.play({ duration: 100, rate: 100 }, () => (ends += 1));
      screen.show(300);
      expect(playback.time).toBe(0);
      expect(ends).toBe(0);
    });
  });

  describe("When it takes no time", () => {
    test("Then it is over with the first picture", () => {
      const screen = new SlowScreen();
      const playback = new Playback(screen.next);
      let ends = 0;
      playback.play({ duration: 0, rate: 60 }, () => (ends += 1));
      screen.show(7);
      expect([playback.time, ends]).toEqual([undefined, 1]);
    });
  });
});
