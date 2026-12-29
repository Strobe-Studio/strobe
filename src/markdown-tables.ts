// Finds the tables of a Markdown text, and changes them line by line. Text only: markdown-table.tsx draws them.
import { type Line, Lines } from "./markdown-lines";

type Align = "start" | "center" | "end";
/** A table from its first line to its last. The first row is its head; every row has as many cells as the longest. */
export type DocTable = { from: number; to: number; cells: string[][]; align: Align[] };
export type Change =
  | { do: "set"; row: number; column: number; text: string }
  | { do: "add_row" | "remove_row"; at: number }
  | { do: "add_column" | "remove_column"; at: number }
  | { do: "align"; column: number; to: Align };
type Cell = { from: number; to: number };

/** Where the cells of a line are, without the | around them. The outer | may be missing. */
export function cellsOf(line: string): Cell[] {
  const cells: Cell[] = [];
  const start = line.length - line.trimStart().length;
  let from = line[start] === "|" ? start + 1 : 0;
  for (let i = from; i < line.length; i++) {
    if (line[i] === "\\") i++;
    else if (line[i] === "|") (cells.push({ from, to: i }), (from = i + 1));
  }
  if (!cells.length || line.slice(from).trim()) cells.push({ from, to: line.length });
  return cells;
}
const read = (line: string) => cellsOf(line).map((c) => line.slice(c.from, c.to).trim().replaceAll("\\|", "|"));

const DASHES = /^\s*:?-+:?\s*$/;
const isDashes = (line: string) => /^[\s|:-]*$/.test(line) && line.includes("|") && cellsOf(line).every((c) => DASHES.test(line.slice(c.from, c.to)));
const alignOf = (dashes: string): Align => (!dashes.endsWith(":") ? "start" : dashes.startsWith(":") ? "center" : "end");

const OTHER = new Set(["block", "quote", "must", "avoid", "bullet", "todo", "done", "number", "h1", "h2", "h3", "h4", "rule"]);
/** Whether a line can be one of a table: it has a |, and is no code, setting, heading, quote or item of a list. */
const takes = (text: string, line: Line | undefined) => text.includes("|") && !!line && !line.parts.some((p) => OTHER.has(p.look));

/** Every table, by its lines. `known` is what Lines has read of them, when that is there already. */
export function tables(lines: string[], known?: Line[]): DocTable[] {
  const all: DocTable[] = [];
  for (let i = 0; i + 1 < lines.length; i++) {
    if (!lines[i].includes("|") || !isDashes(lines[i + 1])) continue;
    known ??= readAll(lines);
    if (!takes(lines[i], known[i]) || !takes(lines[i + 1], known[i + 1])) continue;
    const dashes = read(lines[i + 1]);
    const head = read(lines[i]);
    if (head.length !== dashes.length) continue;
    let to = i + 1;
    while (to + 1 < lines.length && takes(lines[to + 1], known[to + 1])) to++;
    const cells = [head, ...lines.slice(i + 2, to + 1).map(read)];
    const wide = cells.reduce((n, row) => Math.max(n, row.length), 0);
    for (const row of cells) while (row.length < wide) row.push("");
    all.push({ from: i, to, cells, align: Array.from({ length: wide }, (_, c) => (c < dashes.length ? alignOf(dashes[c]) : "start")) });
    i = to;
  }
  return all;
}
function readAll(lines: string[]) {
  const all = new Lines();
  all.take(lines.join("\n"));
  return all.read;
}

/** The line of a row: the dashes are the second line, and no row. */
export const lineOf = (table: DocTable, row: number) => table.from + (row ? row + 1 : 0);
/** The row on a line. That of the dashes is the head. */
export const rowOf = (table: DocTable, line: number) => Math.max(0, line - table.from - 1);

/** What is typed into a cell, as it stands in the file. */
export function written(text: string) {
  let out = "";
  const flat = text.replace(/\s*[\r\n]+\s*/g, " ").trim();
  for (let i = 0; i < flat.length; i++) {
    if (flat[i] === "\\" && i + 1 < flat.length) out += flat[i] + flat[++i];
    else out += flat[i] === "|" ? "\\|" : flat[i];
  }
  // A single \ at the end would take the | behind the cell.
  return /(^|[^\\])(\\\\)*\\$/.test(out) ? `${out}\\` : out;
}

/** The line when it reads as these cells, else those cells written anew: a line without outer | cannot begin or end with an empty cell. */
function sure(old: string, line: string, cells: string[]) {
  const now = cellsOf(line).map((c) => line.slice(c.from, c.to).trim());
  return line.includes("|") && now.length === cells.length && now.every((c, i) => c === cells[i]) ? line : `${/^\s*/.exec(old)![0]}| ${cells.join(" | ")} |`;
}
const raw = (line: string) => cellsOf(line).map((c) => line.slice(c.from, c.to).trim());

/** The line with another text in one cell. The other cells keep every space, and the columns stay in line where there is room. */
function set(line: string, column: number, text: string) {
  const cells = raw(line);
  const at = cellsOf(line)[column];
  if (!at) {
    while (cells.length < column) cells.push("");
    const more = [...cells.slice(raw(line).length), text];
    const end = line.trimEnd();
    const closed = end.endsWith("|") && cellsOf(end).at(-1)!.to < end.length;
    return sure(line, closed ? `${end}${more.map((c) => ` ${c} |`).join("")}` : `${end}${more.map((c) => ` | ${c}`).join("")}`, [...cells, text]);
  }
  const was = line.slice(at.from, at.to);
  const lead = was.trim() ? /^\s*/.exec(was)![0] : " ";
  const gap = !was.trim() || /\s$/.test(was);
  const now = gap ? `${`${lead}${text}`.padEnd(was.length - 1)} ` : lead + text;
  cells[column] = text;
  return sure(line, line.slice(0, at.from) + now + line.slice(at.to), cells);
}

function addCell(line: string, at: number, text: string) {
  const cells = cellsOf(line);
  if (at > cells.length) return line;
  const next = raw(line);
  next.splice(at, 0, text.trim());
  if (at < cells.length) return sure(line, `${line.slice(0, cells[at].from)}${text}|${line.slice(cells[at].from)}`, next);
  const end = cells[at - 1].to;
  return sure(line, line[end] === "|" ? `${line.slice(0, end + 1)}${text}|${line.slice(end + 1)}` : `${line}|${text}`, next);
}
function removeCell(line: string, at: number) {
  const cells = cellsOf(line);
  if (at >= cells.length) return line;
  const next = raw(line);
  next.splice(at, 1);
  const { from, to } = cells[at];
  return sure(line, line[to] === "|" ? line.slice(0, from) + line.slice(to + 1) : line.slice(0, Math.max(0, from - 1)), next);
}

/** One change, as lines from `from` to `to` to put there. None: the table is gone. */
export function change(lines: string[], table: DocTable, what: Change): string[] {
  const own = lines.slice(table.from, table.to + 1);
  const wide = cellsOf(own[1]).length;
  switch (what.do) {
    case "set": {
      const line = lineOf(table, what.row) - table.from;
      const text = written(what.text);
      if ((raw(own[line])[what.column] ?? "") === text) return own;
      own[line] = set(own[line], what.column, text);
      // The head and the dashes have as many cells, or it is no table any more.
      if (line === 0) while (cellsOf(own[1]).length < cellsOf(own[0]).length) own[1] = addCell(own[1], cellsOf(own[1]).length, "---");
      return own;
    }
    case "add_row": {
      const empty = `${/^\s*/.exec(own[1])![0]}|${cellsOf(own[1]).map((c) => `${" ".repeat(Math.max(3, c.to - c.from))}|`).join("")}`;
      // Above the head: the new row is the head then.
      if (what.at <= 0) return [empty, own[1], own[0], ...own.slice(2)];
      own.splice(Math.min(what.at + 1, own.length), 0, empty);
      return own;
    }
    case "remove_row":
      if (what.at > 0) return (own.splice(what.at + 1, 1), own);
      if (own.length < 3) return [];
      // The row below becomes the head, with as many cells as there are dashes.
      return fitted([own[2], own[1], ...own.slice(3)]);
    case "add_column":
      return fitted(own.map((line, i) => addCell(line, what.at, i === 1 ? "---" : "   ")));
    case "remove_column":
      if (wide < 2 && what.at < wide) return [];
      return own.map((line) => removeCell(line, what.at));
    case "align": {
      const at = cellsOf(own[1])[what.column];
      if (!at) return own;
      const was = own[1].slice(at.from, at.to);
      if (alignOf(was.trim()) === what.to) return own;
      const long = Math.max(3, was.trim().length);
      const dashes = { start: "-".repeat(long), center: `:${"-".repeat(long - 2)}:`, end: `${"-".repeat(long - 1)}:` }[what.to];
      own[1] = own[1].slice(0, at.from) + was.replace(was.trim(), dashes) + own[1].slice(at.to);
      return own;
    }
  }
}
/** The same lines, the head and the dashes with as many cells. */
function fitted(own: string[]) {
  const [head, dashes] = [cellsOf(own[0]).length, cellsOf(own[1]).length];
  if (head < dashes) own[0] = sure(own[0], own[0], [...raw(own[0]), ...Array<string>(dashes - head).fill("")]);
  for (let i = dashes; i < head; i++) own[1] = addCell(own[1], i, "---");
  return own;
}

/** The line of dashes below a line of cells typed by hand. */
export const dashesFor = (line: string) => `${/^\s*/.exec(line)![0]}|${cellsOf(line).map(() => "---|").join("")}`;
/** Whether somebody has typed the head of a table here: a line that begins and ends with |, with no table above it. */
export const isHead = (lines: string[], line: number, known: Line[]) =>
  /^\s*\|.*\|\s*$/.test(lines[line] ?? "") && /[^\s|:-]/.test(lines[line]) && takes(lines[line], known[line]) && !(line > 0 && takes(lines[line - 1], known[line - 1]));

export const toCsv = (table: DocTable) => table.cells.map((row) => row.map((c) => (/[",\n\r]|^\s|\s$/.test(c) ? `"${c.replaceAll('"', '""')}"` : c)).join(",")).join("\n");
