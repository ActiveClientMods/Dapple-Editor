import { describeFailure } from "../backend/describe-failure";
import type { FileBackend } from "../backend/file-backend";
import type { FileOnDisk } from "../backend/generated/FileOnDisk";
import type { SaveOutcome } from "../backend/generated/SaveOutcome";
import type { SettingsFile } from "../backend/generated/SettingsFile";
import type { ChangeOf, EditableFile, OpenFile } from "./open-file.svelte";

/** The parts of the backend that save and compare. */
type SavingBackend<File extends EditableFile> = Pick<
  FileBackend<File, never, ChangeOf<File>>,
  "saveFile" | "restoreBackup" | "compareWithDisk" | "reapplyChanges" | "readFileAgain"
>;

/** What saving needs of the file with the changes. */
type ChangedFile<File extends EditableFile> = Pick<
  OpenFile<File, never>,
  "file" | "changes" | "readings" | "steps" | "load"
>;

/** What happened to the file on the disk while it was open. */
export type Conflict = Exclude<FileOnDisk, "same">;

/** Something that just happened to a file. */
interface News<File> {
  /** The file in the state that it is about. */
  readonly file: File;
  /** What to tell about it, as sentences for the user. */
  readonly messages: readonly string[];
  /** The version from before, if this can be taken back. */
  readonly previous?: number;
}

/** What the user reads when the file was read again without asking. */
const READ_AGAIN = "Another program changed the file. Dapple shows its new content.";

/**
 * Brings the changes to the disk, and notices when another program changed the file there. Without another type, it
 * is the settings file.
 */
export class Saving<File extends EditableFile = SettingsFile> {
  /** Saves and compares. */
  readonly #backend: SavingBackend<File>;

  /** The file with the changes. */
  readonly #openFile: ChangedFile<File>;

  /** What happened on the disk since which reading, and whether the user goes on anyway. */
  #found = $state.raw<{ readonly reading: number; readonly conflict: Conflict; readonly isAccepted: boolean }>();

  /** The changes that didn't fit any more in which reading. */
  #lost = $state.raw<{ readonly reading: number; readonly changes: readonly ChangeOf<File>[] }>();

  /** What to tell about which state of the file. */
  #news = $state.raw<News<File>>();

  /** Whether the file is being saved now. */
  isSaving = $state(false);

  /** Why the file can't be compared with the disk, as a sentence for the user. */
  failure = $state<string>();

  /**
   * Saves a file.
   *
   * @param backend - Saves and compares.
   * @param openFile - The file.
   */
  constructor(backend: SavingBackend<File>, openFile: ChangedFile<File>) {
    this.#backend = backend;
    this.#openFile = openFile;
  }

  /**
   * What the user has to decide about, as their changes and the disk don't fit together.
   *
   * @returns What happened, or nothing if all is well or the user goes on editing.
   */
  get conflict(): Conflict | undefined {
    const found = this.#found;
    return found?.reading === this.#openFile.readings && !found.isAccepted ? found.conflict : undefined;
  }

  /**
   * The changes that couldn't be made again in the newer file.
   *
   * @returns The changes, until the user has read them or the file is saved.
   */
  get lost(): readonly ChangeOf<File>[] {
    return this.#lost?.reading === this.#openFile.readings ? this.#lost.changes : [];
  }

  /**
   * What just happened, as sentences for the user.
   *
   * @returns The sentences. They are gone with the next change.
   */
  get messages(): readonly string[] {
    return this.#current?.messages ?? [];
  }

  /**
   * Whether the last save can be taken back.
   *
   * @returns True until something else happens to the file.
   */
  get canTakeBack(): boolean {
    return this.#current?.previous !== undefined;
  }

  /**
   * What just happened to the file.
   *
   * @returns It, or nothing if the file was changed since.
   */
  get #current(): News<File> | undefined {
    return this.#news?.file === this.#openFile.file ? this.#news : undefined;
  }

  /**
   * Saves all changes that are there when the earlier steps are done.
   *
   * @returns How it ended, or nothing if there was nothing to save or the reason of a failure is known.
   */
  async save(): Promise<SaveOutcome<File>["kind"] | undefined> {
    let ending: SaveOutcome<File>["kind"] | undefined;
    await this.#openFile.steps.run(async () => {
      if (this.#openFile.changes.length === 0) return;
      this.isSaving = true;
      try {
        const outcome = await this.#backend.saveFile();
        ending = outcome.kind;
        await this.#finish(outcome);
      } finally {
        this.isSaving = false;
      }
    });
    return ending;
  }

  /**
   * Replaces the file by an earlier version, unless the user wants to keep their changes.
   *
   * @param version - The version.
   * @returns A promise that is done when it is there or the reason is known.
   */
  restore(version: number): Promise<void> {
    return this.replace(() => this.#backend.restoreBackup(version));
  }

  /**
   * Gives the file another content from somewhere else, unless the user wants to keep their changes.
   *
   * @param write - Writes it, and returns how it ended or nothing if the user keeps the changes.
   * @returns A promise that is done when it is there or the reason is known.
   */
  replace(write: () => Promise<SaveOutcome<File> | null>): Promise<void> {
    return this.#openFile.steps.run(async () => {
      const outcome = await write();
      if (outcome) await this.#finish(outcome);
    });
  }

  /**
   * Brings back the version from before the last save.
   *
   * @returns A promise that is done when it is there or the reason is known.
   */
  async takeBack(): Promise<void> {
    const previous = this.#current?.previous;
    if (previous !== undefined) await this.restore(previous);
  }

  /**
   * Hears that earlier versions were deleted. The last save can't be taken back if its version is gone.
   *
   * @param version - The version. Without one, all are gone.
   */
  forgetVersion(version?: number): void {
    const news = this.#news;
    if (!news || (version !== undefined && news.previous !== version)) return;
    this.#news = { file: news.file, messages: news.messages };
  }

  /**
   * Looks whether another program changed the file. Without own changes, the new content is just shown.
   *
   * @returns A promise that is done when it is known.
   */
  async look(): Promise<void> {
    try {
      await this.#openFile.steps.queue(() => this.#compare());
      this.failure = undefined;
    } catch (error) {
      this.failure = describeFailure(error);
    }
  }

  /**
   * Reads the newer file and makes the changes in it once more.
   *
   * @returns A promise that is done when they are there or the reason is known.
   */
  reapply(): Promise<void> {
    return this.#openFile.steps.run(async () => {
      const { file, lost } = await this.#backend.reapplyChanges();
      this.#load(file, lost.length === 0 ? ["Your changes are in the new content now. They are not saved yet."] : []);
      this.#lost = { reading: this.#openFile.readings, changes: lost };
    });
  }

  /**
   * Reads the newer file and gives the changes up.
   *
   * @returns A promise that is done when it is there or the reason is known.
   */
  drop(): Promise<void> {
    return this.#openFile.steps.run(() => this.#readAgain([]));
  }

  /** Goes on with the changes as they are. Saving asks once more. */
  keepEditing(): void {
    if (this.#found) this.#found = { ...this.#found, isAccepted: true };
  }

  /** Puts the list of lost changes away. */
  forgetLost(): void {
    this.#lost = undefined;
  }

  /**
   * Shows how writing to the disk ended.
   *
   * @param outcome - How it ended.
   */
  async #finish(outcome: SaveOutcome<File>): Promise<void> {
    if (outcome.kind === "saved") {
      this.#load(outcome.file, outcome.messages, outcome.previous);
    } else if (outcome.kind === "changedOnDisk") {
      this.#found = undefined;
      await this.#compare();
    }
  }

  /** Compares the file with the disk and does what follows from it. */
  async #compare(): Promise<void> {
    if (!this.#openFile.file) return;
    const found = await this.#backend.compareWithDisk();
    if (found === "same") this.#found = undefined;
    else if (found === "changed" && this.#openFile.changes.length === 0) await this.#readAgain([READ_AGAIN]);
    else this.#notice(found);
  }

  /**
   * Remembers what happened on the disk. If the user already goes on in spite of it, they aren't asked again.
   *
   * @param conflict - What happened.
   */
  #notice(conflict: Conflict): void {
    const reading = this.#openFile.readings;
    const isKnown = this.#found?.reading === reading && this.#found.conflict === conflict;
    if (!isKnown) this.#found = { reading, conflict, isAccepted: false };
  }

  /**
   * Reads the file again without its changes.
   *
   * @param messages - What to tell about it.
   */
  async #readAgain(messages: readonly string[]): Promise<void> {
    const file = await this.#backend.readFileAgain(true);
    if (file) this.#load(file, messages);
  }

  /**
   * Shows a file as it is on the disk now.
   *
   * @param file - The file.
   * @param messages - What to tell about it.
   * @param previous - The version from before, if this can be taken back.
   */
  #load(file: File, messages: readonly string[], previous?: number): void {
    this.#openFile.load(file);
    this.#news = previous === undefined ? { file, messages } : { file, messages, previous };
  }
}
