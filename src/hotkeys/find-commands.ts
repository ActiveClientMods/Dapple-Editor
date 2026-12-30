import type { CommandInfo } from "../backend/generated/CommandInfo";

/**
 * Finds commands by words from their name or their description. Those whose name fits come first.
 *
 * @param commands - All commands.
 * @param query - The words. Without any, every command fits.
 * @returns The commands that have all words.
 */
export function findCommands(commands: readonly CommandInfo[], query: string): CommandInfo[] {
  const words = query
    .toLowerCase()
    .split(/[\s-]+/)
    .filter((word) => word !== "");
  const hasAll = (text: string): boolean => words.every((word) => text.toLowerCase().includes(word));
  const byName = commands.filter(({ name }) => hasAll(name));
  const byDescription = commands.filter(({ name, description }) => !hasAll(name) && hasAll(`${name} ${description}`));
  // What starts like the text is most likely the right one
  const isStart = ({ name }: CommandInfo): boolean => name.startsWith(words.join("-"));
  return [...byName.filter(isStart), ...byName.filter((one) => !isStart(one)), ...byDescription];
}
