// What Enter, Tab and Shift+Tab do in a list or a quote. Works out the changes; markdown.tsx makes them.

/** A change on one line: from and to are columns. */
export type Change = { line: number; from: number; to: number; text: string };
type Item = { quote: string; indent: string; mark: string; number: number | null; gap: string; box: string };

/** The start of a line in a list or a quote. An item without a mark is a line of a quote. */
function itemOf(text: string): Item | null {
  const m = /^((?:\s{0,3}>[ \t]?)*)(?:([ \t]*)([-*+]|(\d{1,9})[.)])([ \t]+)(\[[ xX]\](?:[ \t]+|$))?)?/.exec(text)!;
  if (m[3] === undefined && !m[1]) return null;
  return { quote: m[1], indent: m[2] ?? "", mark: m[3] ?? "", number: m[4] ? +m[4] : null, gap: m[5] ?? "", box: m[6] ?? "" };
}
const lengthOf = (i: Item) => i.quote.length + i.indent.length + i.mark.length + i.gap.length + i.box.length;
/** How far in a line starts, a tab counting to the next fourth column. */
const wide = (space: string) => [...space].reduce((n, c) => (c === "\t" ? n + 4 - (n % 4) : n + 1), 0);
const numbered = (i: Item, n: number) => n + i.mark.slice(-1);

/** Enter: the next item, or the end of the list when the item is empty. Null: an ordinary new line. */
export function enter(lines: string[], line: number, column: number): Change | null {
  const text = lines[line];
  const item = itemOf(text);
  if (!item || column < lengthOf(item)) return null;
  if (!text.slice(lengthOf(item)).trim()) return { line, from: item.mark ? item.quote.length : 0, to: text.length, text: "" };
  // A quote goes on with a space after its last >, however it was written.
  const quote = item.quote && !/\s$/.test(item.quote) ? `${item.quote} ` : item.quote;
  const mark = item.number === null ? item.mark : numbered(item, item.number + 1);
  const rest = /^[ \t]*/.exec(text.slice(column))![0].length;
  return { line, from: column, to: column + rest, text: `\n${quote}${item.indent}${mark}${item.gap}${item.box && "[ ] "}` };
}

/** Whether Tab moves something here. */
export const isItem = (text: string | undefined) => !!text && !!itemOf(text)?.mark;

/** The nearest item above that `wanted` takes, in the same list. */
function above(lines: string[], line: number, wanted: (width: number) => boolean) {
  for (let i = line - 1; i >= 0; i--) {
    const bare = lines[i].replace(/^(?:\s{0,3}>[ \t]?)+/, "");
    const item = itemOf(lines[i]);
    if (item?.mark) {
      if (wanted(wide(item.indent))) return item;
    } else if (/^\S/.test(bare)) return null;
  }
  return null;
}

/** Tab (1) and Shift+Tab (-1) on the items of these lines. The lines after the first move as far as the first. */
export function move(lines: string[], first: number, last: number, way: 1 | -1): Change[] {
  while (first < last && !isItem(lines[first])) first++;
  const item = itemOf(lines[first]);
  if (!item?.mark) return [];
  const now = wide(item.indent);
  // In: under the text of the item above. Out: as far in as the nearest item that is further out.
  const over = above(lines, first, (w) => (way > 0 ? w <= now : w < now));
  let indent = "";
  if (way > 0) {
    if (!over) return [];
    // The item above is further out already: this one is as far in as it can be.
    if (wide(over.indent) < now) return [];
    indent = over.indent + " ".repeat(over.mark.length + 1);
  } else {
    if (!now) return [];
    indent = over?.indent ?? "";
  }
  const to = wide(indent);
  const start = item.quote.length;
  const changes: Change[] = [{ line: first, from: start, to: start + item.indent.length, text: indent }];
  if (item.number !== null) {
    // Its number follows the one before it at its new place.
    const before = above(lines, first, (w) => w <= to);
    const n = before && wide(before.indent) === to && before.number !== null ? before.number + 1 : 1;
    if (n !== item.number) changes[0] = { line: first, from: start, to: start + item.indent.length + item.mark.length, text: indent + numbered(item, n) };
  }
  for (let line = first + 1; line <= last; line++) {
    const next = itemOf(lines[line]);
    if (!next?.mark) continue;
    const from = next.quote.length;
    if (to > now) changes.push({ line, from, to: from, text: " ".repeat(to - now) });
    else changes.push({ line, from, to: from + next.indent.length, text: " ".repeat(Math.max(0, wide(next.indent) - (now - to))) });
  }
  return changes;
}
