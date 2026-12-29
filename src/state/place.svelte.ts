import { FILE, MONITORS, pageOf } from "../settings/pages";
import type { SettingsPath } from "../settings/values";

/** Which page the window shows. */
export class Place {
  /** The title of the page. */
  page = $state(MONITORS);

  /** The setting that the page should lead to. An empty way leads to none. */
  target = $state.raw<SettingsPath>([]);

  /** What the user looks for. While there is something, the results stand in place of the page. */
  query = $state("");

  /** How often the page was changed. The page is made anew then, and starts at the top. */
  visit = $state(0);

  /**
   * Goes to another page.
   *
   * @param page - Its title.
   */
  open(page: string): void {
    this.query = "";
    if (page !== this.page) this.#go(page, []);
  }

  /**
   * Goes to a setting.
   *
   * @param path - The way to it. An empty one means the whole file.
   */
  show(path: SettingsPath): void {
    this.query = "";
    const [name] = path;
    this.#go(typeof name === "string" ? pageOf(name) : FILE, path);
  }

  /**
   * Changes the page.
   *
   * @param page - Its title.
   * @param target - The setting it should lead to.
   */
  #go(page: string, target: SettingsPath): void {
    this.page = page;
    this.target = target;
    this.visit++;
  }
}
