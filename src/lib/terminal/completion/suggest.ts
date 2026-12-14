/**
 * The ghost-text auto-complete's ranking: given what's typed at the shell
 * prompt, returns the most likely full command line (always starting with
 * the typed text), or null. Sources, in priority order:
 *
 * 1. History — the user's shell history and commands run in Glyph, ranked
 *    by how often, how recently, and whether they were run in this folder.
 * 2. Command knowledge — files/folders, ssh hosts, subcommands and flags,
 *    picked by what the command at the start of the line takes
 *    (see `commandSpecs.ts`).
 *
 * Pure apart from the `listPaths`/`sshHosts` callbacks the caller passes.
 */

import { COMMAND_NAMES, COMMAND_SPECS, type ArgKind, type CommandSpec } from "./commandSpecs";

export type HistoryItem = {
  command: string;
  count: number;
  /** Position of its newest use; higher is more recent. */
  last: number;
  /** Folders it was run in (only known for commands run in Glyph). */
  cwds: string[];
};

export type SuggestContext = {
  history: HistoryItem[];
  /** The highest `last` in `history`, for normalizing recency. */
  historyMax: number;
  /** The shell's current folder, when known. */
  cwd: string | null;
  /** Files/folders matching a partly typed path, each the full
   * replacement for it (folders end in `/`). */
  listPaths: (partial: string, dirsOnly: boolean) => Promise<string[]>;
  sshHosts: () => Promise<string[]>;
};

/** Words that run the command after them, so the real command is the
 * next word (`sudo apt install` completes like `apt install`). */
const COMMAND_PREFIXES = new Set(["sudo", "doas", "time", "nohup", "exec", "command", "builtin", "nice"]);

/** Characters a shell needs backslash-escaped in an unquoted word. */
const SHELL_SPECIAL = /([\s'"\\$`!&;|()<>*?#{}[\]~])/g;

type Token = {
  /** The word with quotes and escapes removed. */
  value: string;
  /** The quote still open at the end of the input, if any. */
  openQuote: '"' | "'" | null;
};

/** Splits the current command (the part after the last `|`, `&&` or `;`)
 * into its finished words and the word being typed — which is empty when
 * the input ends in a space. */
export function tokenize(input: string): { words: string[]; current: Token } {
  let words: string[] = [];
  let value = "";
  let inWord = false;
  let quote: '"' | "'" | null = null;

  for (let i = 0; i < input.length; i++) {
    const c = input[i];
    if (quote) {
      if (c === quote) quote = null;
      else if (c === "\\" && quote === '"' && i + 1 < input.length) value += input[++i];
      else value += c;
      continue;
    }
    if (c === "\\" && i + 1 < input.length) {
      value += input[++i];
      inWord = true;
    } else if (c === "'" || c === '"') {
      quote = c;
      inWord = true;
    } else if (/\s/.test(c)) {
      if (inWord) words.push(value);
      value = "";
      inWord = false;
    } else if (c === "|" || c === "&" || c === ";") {
      words = [];
      value = "";
      inWord = false;
    } else {
      value += c;
      inWord = true;
    }
  }
  return { words, current: { value, openQuote: quote } };
}

function longestCommonPrefix(items: string[]): string {
  if (!items.length) return "";
  let prefix = items[0];
  for (const item of items.slice(1)) {
    let i = 0;
    while (i < prefix.length && i < item.length && prefix[i] === item[i]) i++;
    prefix = prefix.slice(0, i);
  }
  return prefix;
}

/** First candidate that extends `typed`, in list order. */
function firstExtending(candidates: Iterable<string>, typed: string): string | null {
  for (const candidate of candidates) {
    if (candidate.length > typed.length && candidate.startsWith(typed)) return candidate;
  }
  return null;
}

function looksLikePath(value: string): boolean {
  return value.includes("/") || value.startsWith(".") || value.startsWith("~");
}

/** The best history entry that extends `input`. */
export function suggestFromHistory(input: string, ctx: Pick<SuggestContext, "history" | "historyMax" | "cwd">): string | null {
  let best: string | null = null;
  let bestScore = -Infinity;
  const max = Math.max(1, ctx.historyMax);
  for (const item of ctx.history) {
    if (item.command.length <= input.length || !item.command.startsWith(input)) continue;
    const score =
      Math.log2(item.count + 1) + 3 * (item.last / max) + (ctx.cwd && item.cwds.includes(ctx.cwd) ? 6 : 0);
    if (score > bestScore) {
      bestScore = score;
      best = item.command;
    }
  }
  return best;
}

/** Appends `completion` (the full word) to `input`, whose current word
 * has value `token.value`, escaping the added part unless it's quoted. */
function extendWord(input: string, token: Token, completion: string | null): string | null {
  if (!completion || completion.length <= token.value.length || !completion.startsWith(token.value)) return null;
  const added = completion.slice(token.value.length);
  return input + (token.openQuote ? added : added.replace(SHELL_SPECIAL, "\\$1"));
}

async function completePath(input: string, token: Token, dirsOnly: boolean, ctx: SuggestContext): Promise<string | null> {
  const matches = (await ctx.listPaths(token.value, dirsOnly)).filter((m) => m.startsWith(token.value));
  return extendWord(input, token, longestCommonPrefix(matches));
}

/** The spec for the command being typed, after walking any subcommands
 * already typed (`git stash p…` → the `stash` spec). */
function resolveSpec(words: string[]): { spec: CommandSpec | null; positional: boolean } {
  let spec: CommandSpec | null = COMMAND_SPECS[words[0]] ?? null;
  let positional = false;
  for (const word of words.slice(1)) {
    if (!spec || word.startsWith("-")) continue;
    const sub: CommandSpec | undefined = spec.subcommands?.[word];
    if (sub && !positional) spec = sub;
    else positional = true;
  }
  return { spec, positional };
}

/** Completion from command knowledge alone (no history). */
export async function suggestFromKnowledge(input: string, ctx: SuggestContext): Promise<string | null> {
  const { words: allWords, current } = tokenize(input);
  let words = allWords;
  while (words.length && COMMAND_PREFIXES.has(words[0])) words = words.slice(1);

  // The first word: a command name, or a script path like ./run.sh.
  if (!words.length) {
    if (!current.value) return null;
    if (looksLikePath(current.value)) return completePath(input, current, false, ctx);
    return extendWord(input, current, firstExtending(COMMAND_NAMES, current.value));
  }

  const { spec, positional } = resolveSpec(words);
  const argKind: ArgKind = spec?.args ?? "none";

  if (current.value.startsWith("-")) {
    return extendWord(input, current, firstExtending(spec?.flags ?? [], current.value));
  }
  if (spec?.subcommands && !positional && current.value) {
    const sub = extendWord(input, current, firstExtending(Object.keys(spec.subcommands), current.value));
    if (sub) return sub;
  }
  if (argKind === "host") {
    // `ssh user@ho…` completes the host part.
    const at = current.value.lastIndexOf("@");
    const user = at >= 0 ? current.value.slice(0, at + 1) : "";
    const hostTyped = current.value.slice(user.length);
    const host = firstExtending(await ctx.sshHosts(), hostTyped);
    if (host) return extendWord(input, current, user + host);
  }
  if (current.value && (looksLikePath(current.value) || argKind === "path" || argKind === "dir")) {
    return completePath(input, current, argKind === "dir", ctx);
  }
  return null;
}

/** The full suggested command line for `input`, or null. */
export async function suggest(input: string, ctx: SuggestContext): Promise<string | null> {
  if (!input.trim()) return null;
  return suggestFromHistory(input, ctx) ?? (await suggestFromKnowledge(input, ctx));
}
