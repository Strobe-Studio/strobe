// The Markdown editor: the text looks formatted while you type, and its marks show only on the line with the cursor.
import { batch, Clipboard, cleanup, computed, effect, type InputRef, keymap, type ScrollRef, signal, untracked, View, type ViewRef } from "nsh";
import { Editor, type EditorBlock, type EditorContextMenuEvent, type EditorDecoration, type EditorRef, type EditorSelection, Input } from "nsh/base";
import { Lines, type Look } from "./markdown-lines";
import type { Stretch } from "./point";
import { type Change, enter, isItem, move } from "./markdown-lists";
import { type Asked, fieldLook, type Shape, plainHeight, shapeOf, Table, TableMenu, widthOf } from "./markdown-table";
import { cellsOf, change as changed, type Change as TableChange, dashesFor, type DocTable, isHead, lineOf, rowOf, tables, toCsv } from "./markdown-tables";

// The sizes here are for look.text at 14. Others are scaled from them.
const COLUMN = 590; // About 64 characters of 15 pixels.
const INSET = 16; // From the coloured edge of a quote to its text.
const LINE = 25; // The height of a row.
const AROUND = 200; // In a long document, how many lines above and below the view are formatted.
const CODE = "ui-monospace";
// Yellow for the marks and what must be, red for what to avoid.
const HOT = "text-amber-600 dark:text-[#ffcf3f]";
const sized = (points: number, scale: number) => Math.round(points * scale);
const box = (scale: number) => `h-[${sized(15, scale)}px] w-[${sized(15, scale)}px] mr-2 items-center justify-center rounded-[4px] border text-[${sized(11, scale)}px] font-bold`;

/** Words with a note. */
export const NOTE = "bg-[#ffcf3f]/15 underline decoration-2 decoration-[#ffcf3f] underline-offset-[3px]";

/**
 * A background behind whole rows. It starts in the margin, where a quote has its coloured edge. nsh keeps a place as wide as a
 * row is high between that and the text, for the marks of folds, which hide the lines of tables here. So this goes over it.
 */
const behind = (scale: number, color: string, edge = "") => ({ lineClass: `right-[-${INSET}px] ${color}`, gutter: { class: `left-[${sized(LINE, scale)}px] ${color} ${edge}` } });
// The row itself has the size too. Otherwise nsh sets its letters now on the line of 15 pixel text, now on their own.
const heading = (fontSize: number) => ({ fontSize, fontWeight: 700 as const, lineClass: `text-[${fontSize}px]` });

/** How everything looks in text of this size: 1 is the size it was made for. */
const looks = (scale: number): Record<Look | "row" | "gone", Omit<EditorDecoration, "range">> => ({
  // nsh 0.11 on Linux drops the last word of a wrapped row that is as wide as the text area: its letters draw a little
  // wider than they were measured, so the word goes to a second line that never shows. Rows that reach into
  // the margin have room for the difference. Only a decoration can do this, the editor's own `line` class is lost.
  row: { lineClass: `right-[-${INSET}px]`, gutter: { class: "bg-transparent" } },
  h1: heading(sized(27, scale)),
  h2: heading(sized(20, scale)),
  h3: heading(sized(17, scale)),
  h4: heading(sized(15, scale)),
  mark: { class: `${HOT} opacity-85` },
  hide: { label: "" },
  // The line of a table that cannot be hidden, because no other line is there to hide it.
  gone: { class: "text-transparent" },
  bold: { fontWeight: 700 },
  italic: { class: "italic" },
  strike: { class: "line-through text-muted-foreground" },
  code: { fontFamily: CODE, class: "bg-foreground/10" },
  link: { class: "underline decoration-[#ffcf3f] underline-offset-[3px]" },
  number: { class: "text-muted-foreground" },
  bullet: { label: "•", labelClass: `w-[${sized(10, scale)}px] text-muted-foreground` },
  todo: { label: "", labelClass: `${box(scale)} border-muted-foreground` },
  done: { label: "✓", labelClass: `${box(scale)} border-[#ffcf3f] bg-[#ffcf3f] text-[#1d1d1f]` },
  doneText: { class: "line-through text-muted-foreground" },
  quote: behind(scale, "bg-transparent", "border-l-[3px] border-muted-foreground/50"),
  must: behind(scale, "bg-[#ffcf3f]/10", "border-l-[3px] border-[#ffcf3f]"),
  avoid: behind(scale, "bg-[#e58a7f]/10", "border-l-[3px] border-[#e58a7f]"),
  mustTitle: { label: "Must", labelClass: `font-bold ${HOT}` },
  avoidTitle: { label: "Avoid", labelClass: "font-bold text-red-600 dark:text-[#e58a7f]" },
  rule: { lineClass: "right-0 border-b border-border" },
  block: { fontFamily: CODE, fontSize: sized(13, scale), ...behind(scale, "bg-foreground/5") },
  table: { fontFamily: CODE, fontSize: sized(13, scale) },
  faint: { class: "text-muted-foreground" },
  // A link has a thin line, so this one is thick and has a little light behind it.
  note: { class: NOTE },
});
const at = (line: number, from: number, to: number) => ({ start: { line, column: from }, end: { line, column: to } });
const NOTHING: EditorDecoration = { range: at(0, 0, 0) };

/**
 * The editor draws a row again only when the numbers of its decorations change, not when a decoration looks different.
 * So a number keeps its look for good: each look has its own places in the list, in each size, and unused ones are empty.
 */
function places() {
  const owned = new Map<string, number[]>();
  let size = 0;
  return (parts: { look: Look | "row" | "gone"; range: EditorDecoration["range"] }[], scale: number) => {
    const how = looks(scale);
    const key = (look: string) => `${look} ${scale}`;
    const used = new Map<string, number>();
    for (const { look } of parts) used.set(look, (used.get(look) ?? 0) + 1);
    for (const [look, count] of used) {
      const own = owned.get(key(look)) ?? [];
      while (own.length < count) own.push(size++);
      owned.set(key(look), own);
    }
    const list = new Array<EditorDecoration>(size).fill(NOTHING);
    for (const { look, range } of parts) {
      const left = used.get(look)! - 1;
      used.set(look, left);
      list[owned.get(key(look))![left]] = { ...how[look], range };
    }
    return list;
  };
}

export type InTables = {
  /** Where the cell with these words is in the window: null while it cannot be seen, undefined when they are in no table. */
  cell: (at: Stretch) => Promise<{ x: number; y: number; width: number; height: number } | null> | undefined;
  /** Takes what is typed in a cell into the text. */
  settle: () => void;
};

export type MarkdownEditorProps = {
  text: string;
  onChange: (text: string) => void;
  onBlur?: () => void;
  /** Ctrl+click on a link: the name in [[name]], or the address. */
  onLink?: (name: string) => void;
  /** The selections changed: every one, the newest last. Lines and columns count from 0. */
  onSelect?: (selections: EditorSelection[]) => void;
  /** A right click on the text. back gives the keys to the text again. */
  onMenu?: (e: EditorContextMenuEvent, back: () => void) => void;
  /** Words that have a note. */
  marks?: Stretch[];
  /** A press on the text, unless it was for a box or a link. */
  onPlace?: (line: number, column: number) => void;
  /** The editor, once it is there, and what belongs to its tables. */
  onEditor?: (editor: EditorRef, tables: InTables) => void;
  /** The text scrolled. */
  onMove?: () => void;
  label?: string;
  /** How large the text is, beside the size it was made for. */
  scale?: number;
};

export function MarkdownEditor(props: MarkdownEditorProps) {
  let editor: EditorRef | undefined;
  const lines = new Lines();
  const place = places();
  const plain = (text: string) => text.replace(/\r\n?/g, "\n");
  // The keys that are ours for a while, also while a text or a field has the cursor.
  const ours = { when: "always", repeat: true, forFocus: true, overFocused: true } as const;
  let said = untracked(() => props.text);
  let crlf = said.includes("\r\n");
  const text = signal(plain(said));
  const version = signal(0);
  lines.take(text());

  const width = signal(0);
  const scale = () => props.scale ?? 1;
  /** The free space at each side of the text. */
  const side = computed(() => Math.max(24, Math.round((width() - COLUMN * scale()) / 2)));
  // Before the marks in the margin: what is left beside them and the place that nsh keeps for folds.
  const margin = () => side() - INSET - sized(LINE, scale());
  const focused = signal(false);
  const carets = signal<EditorSelection[]>([]);
  // The lines that show their marks, as text so that moving within a line changes nothing.
  const here = computed(() =>
    focused() ? carets().map(({ anchor, head }) => `${Math.min(anchor.line, head.line)}-${Math.max(anchor.line, head.line)}`).join() : "",
  );
  // The lines that are formatted. The rest of a long document only gets its headings, so that heights stay right.
  const near = signal({ from: 0, to: AROUND * 2 });
  const isHere = (line: number, spans: string) => spans.split(",").some((s) => s && line >= +s.split("-")[0] && line <= +s.split("-")[1]);

  // ---- tables ----

  type Found = DocTable & { raw: string };
  let former: Found[] = [];
  const all = computed(() => {
    version();
    // A table that did not change keeps its cells, so that nothing is worked out again for it.
    const had = new Map(former.map((t) => [t.raw, t]));
    return (former = tables(lines.text, lines.read).map((t) => {
      const raw = lines.text.slice(t.from, t.to + 1).join("\n");
      return { ...(had.get(raw) ?? t), from: t.from, to: t.to, raw };
    }));
  });
  const has = (t: DocTable, line: number) => line >= t.from && line <= t.to;
  const tableAt = (line: number) => all().find((t) => has(t, line));
  /** The table with the cursor shows as text: it was asked for, or somebody types there. */
  const writing = signal(false);
  const drawn = computed(() => all().map((table, i) => ({ table, i })).filter(({ table }) => !(writing() && carets().some(({ head, anchor }) => has(table, head.line) || has(table, anchor.line)))));
  /**
   * How a table stands in place of its lines. nsh hides lines only under one that stays, so they go under the line above, and the
   * table is above the line below. At the start or the end of a text there is none: one line stays, empty to look at.
   */
  const stand = ({ from, to }: DocTable) => {
    if (!from) return { hides: { startLine: 0, endLine: to }, beside: 0, stays: 0 };
    return to + 1 < lines.text.length ? { hides: { startLine: from - 1, endLine: to }, beside: to + 1, stays: -1 } : { hides: { startLine: from - 1, endLine: to - 1 }, beside: to, stays: to };
  };
  const folds = computed(() => drawn().map(({ table }) => stand(table).hides).filter((f) => f.endLine > f.startLine));
  const refold = () => editor?.setFolds(untracked(folds));
  effect(() => (folds(), refold()));

  const room = computed(() => Math.max(1, width() - 2 * side()));
  const shapes = new Map<string, Shape>();
  const heights = new Map<string, number>();
  const measured = signal(0);
  const keyOf = (t: Found) => `${room()} ${scale()} ${t.raw}`;
  const shape = (t: Found) => {
    const key = keyOf(t);
    let found = shapes.get(key);
    if (!found) {
      if (shapes.size > 1000) shapes.clear();
      shapes.set(key, (found = shapeOf(t, room(), scale())));
    }
    return found;
  };
  const heightOf = (t: Found) => heights.get(keyOf(t)) ?? plainHeight(t, room(), scale()) ?? shape(t).height;
  const blocks = computed(() => {
    measured();
    return width() ? drawn().map(({ table, i }): EditorBlock => ({ id: `table-${i}`, line: stand(table).beside, placement: "above", height: heightOf(table) })) : [];
  });

  const decorations = computed(() => {
    version();
    const spans = here() ? here().split(",").map((s) => s.split("-").map(Number)) : [];
    const parts: Parameters<typeof place>[0] = [{ look: "row", range: { start: { line: 0, column: 0 }, end: { line: lines.text.length, column: 0 } } }];
    const { from, to } = near();
    const hidden = new Set<number>();
    for (const { table } of drawn()) {
      for (let line = Math.max(from, table.from); line <= Math.min(to, table.to); line++) hidden.add(line);
      const { stays } = stand(table);
      if (stays >= 0) parts.push({ look: "gone", range: at(stays, 0, lines.text[stays].length) });
    }
    for (let line = from; line < Math.min(to, lines.read.length); line++) {
      if (hidden.has(line)) continue;
      const on = spans.some(([a, b]) => line >= a && line <= b);
      for (const p of lines.read[line].parts) if (!p.only || (p.only === "here") === on) parts.push({ look: p.look, range: at(line, p.from, p.to) });
    }
    for (const line of lines.headings()) {
      if (line >= from && line < to) continue;
      const { look, from: a, to: b } = lines.read[line].heading!;
      parts.push({ look, range: at(line, a, b) });
    }
    for (const { from: a, to: b } of props.marks ?? [])
      for (let line = Math.max(from, a.line); line <= Math.min(to - 1, b.line, lines.text.length - 1); line++) {
        if (hidden.has(line)) continue;
        const [start, end] = [line === a.line ? a.column : 0, line === b.line ? b.column : lines.text[line].length];
        if (end > start) parts.push({ look: "note", range: at(line, start, end) });
      }
    return place(parts, scale());
  });

  const linkAt = (line: number, column: number) => lines.read[line]?.links.find((l) => column >= l.from && column < l.to);

  /** Does something that may change heights above the view, and keeps a line where it was. The line may get a new number. */
  const holding = async (line: number, act: () => number) => {
    if (!editor) return void act();
    const offset = editor.scrollOffset();
    const was = editor.rangeBounds(at(line, 0, 0));
    const then = act();
    if ((await offset).y <= 0) return editor.setScrollOffset({ x: 0, y: 0 });
    const [[from], [to], now] = await Promise.all([was, editor.rangeBounds(at(then, 0, 0)), editor.scrollOffset()]);
    const moved = from && to ? to.bounds.origin.y - from.bounds.origin.y : 0;
    if (Math.abs(moved) > 0.5) editor.setScrollOffset({ x: 0, y: now.y + moved });
  };

  // The first line in view, to hold it still when the text above it changes from outside.
  let top = 0;
  const seen = async () => {
    const view = await editor?.visibleRange();
    if (!view) return;
    top = view.start.line;
    const end = view.end.line;
    const { from, to } = untracked(near);
    const edge = AROUND / 4;
    if ((from > 0 && top < from + edge) || (to < lines.read.length && end > to - edge))
      void holding(top, () => (near.set({ from: Math.max(0, top - AROUND), to: end + AROUND }), top));
  };

  const take = (value: string) => {
    const change = lines.take(value);
    const { first, was, now } = change;
    batch(() => {
      text.set(value);
      version.update((v) => v + 1);
      // The open cell goes with its line.
      open.update((o) => (o && o.line >= first + was ? { ...o, line: o.line + now - was } : o));
    });
    // An edit shows the lines that it touches.
    refold();
    return change;
  };

  /** The place of a character: its line and column. */
  const spot = (value: string, offset: number) => {
    let line = 0;
    let start = 0;
    for (let i = value.indexOf("\n"); i >= 0 && i < offset; i = value.indexOf("\n", i + 1)) (line++, (start = i + 1));
    return { line, column: offset - start };
  };

  // The text changed from outside: only the part that differs is replaced, so the cursor stays with its words, and the
  // line at the top of the view stays where it is.
  const fromOutside = async (value: string) => {
    if (!editor) return void take(value);
    const held = top;
    await holding(held, () => {
      const o = open();
      const row = o && tableAt(o.line)?.cells[rowOf(tableAt(o.line)!, o.line)];
      edit(value);
      const { first, was, now } = take(value);
      // The row of the open cell changed too: it is the one that is most like it.
      if (o && row && o.line >= first && o.line < first + was) {
        const like = (line: number) => {
          const t = tableAt(line);
          return t && line !== t.from + 1 ? t.cells[rowOf(t, line)].filter((c, i) => c && c === row[i]).length : -1;
        };
        const best = Array.from({ length: now }, (_, i) => first + i).sort((a, b) => like(b) - like(a) || Math.abs(a - o.line) - Math.abs(b - o.line))[0];
        if (best !== undefined && like(best) > 0) open.set({ ...o, line: best });
      }
      return first + was <= held ? held + now - was : held;
    });
    recheck(true);
    void seen();
  };
  // The editor tells of every edit a little later, also of ours. When two follow each other, the first one is told after the second.
  let given: string[] = [];
  /** Makes the editor's text this one, as one step to undo. */
  const edit = (value: string) => {
    const old = text();
    const most = Math.min(old.length, value.length);
    let a = 0;
    while (a < most && old[a] === value[a]) a++;
    let z = 0;
    while (z < most - a && old[old.length - 1 - z] === value[value.length - 1 - z]) z++;
    // Two units make up an emoji: never cut between them.
    if (a && old.charCodeAt(a - 1) >> 10 === 0x36) a--;
    if (z && old.charCodeAt(old.length - z) >> 10 === 0x37) z--;
    given.push(value);
    editor?.edit([{ range: { start: spot(old, a), end: spot(old, old.length - z) }, text: value.slice(a, value.length - z) }]);
  };
  effect(() => {
    const value = props.text;
    untracked(() => {
      if (value === said) return;
      said = value;
      crlf = value.includes("\r\n");
      void fromOutside(plain(value));
    });
  });

  /** A change of our own, beside what is typed in the editor. */
  const put = (value: string) => {
    if (value === text()) return;
    edit(value);
    take(value);
    said = crlf ? value.replace(/\n/g, "\r\n") : value;
    props.onChange(said);
  };
  const alter = (t: DocTable, what: TableChange) => put([...lines.text.slice(0, t.from), ...changed(lines.text, t, what), ...lines.text.slice(t.to + 1)].join("\n"));

  // ---- the open cell ----

  /** The cell with the cursor, by its line in the text. `was` is what the text says, and `draft` what is typed. */
  const open = signal<{ line: number; column: number; was: string } | null>(null);
  const draft = signal("");
  const spotOfField = signal({ x: 0, y: -10000, width: 0, height: 0 });
  let around: ViewRef | undefined;
  let field: InputRef | undefined;
  const cells = new Map<string, ViewRef>();
  const scrollers = new Map<number, ScrollRef>();
  const viewOf = (line: number, column: number) => {
    const i = all().findIndex((t) => has(t, line));
    return i < 0 ? undefined : cells.get(`${i} ${rowOf(all()[i], line)} ${column}`);
  };
  const cellAt = (line: number, column: number) => {
    const t = tableAt(line);
    return t?.cells[rowOf(t, line)][column];
  };
  /** Puts the field over its cell. With `show` the cell comes into view. */
  const cover = async (show = false) => {
    const o = open();
    if (!o) return;
    const [cell, page] = await Promise.all([viewOf(o.line, o.column)?.measure(), around?.measure()]);
    if (!page || open()?.line !== o.line || open()?.column !== o.column) return;
    // Its table is far out of view, and not there.
    if (!cell) return spotOfField.update((s) => ({ ...s, y: -10000 }));
    const { width: wide, height: tall } = cell.bounds.size;
    const [x, y] = [cell.pagePosition.x - page.pagePosition.x, cell.pagePosition.y - page.pagePosition.y];
    spotOfField.set({ x, y, width: wide, height: tall });
    if (!show) return;
    const over = y < 0 ? y - 8 : Math.max(0, Math.min(y - 8, y + tall + 8 - page.bounds.size.height));
    if (over) {
      const now = await editor!.scrollOffset();
      editor!.setScrollOffset({ x: 0, y: Math.max(0, now.y + over) });
    }
    const [left, right] = [side(), side() + room()];
    if (x < left || x + wide > right) {
      const t = tableAt(o.line);
      if (t) scrollers.get(all().indexOf(t))?.scrollTo({ x: shape(t).columns.slice(0, o.column).reduce((n, w) => n + w, 0), animated: false });
    }
  };
  /** Takes what is typed into the text, in one step to undo. */
  const commit = () => {
    const o = open();
    const t = o && tableAt(o.line);
    if (!t || draft() === o.was) return;
    alter(t, { do: "set", row: rowOf(t, o.line), column: o.column, text: draft() });
    const was = cellAt(o.line, o.column) ?? "";
    batch(() => (open.set({ ...o, was }), draft.set(was)));
  };
  const openCell = (t: DocTable, row: number, column: number) => {
    const [line, was] = [lineOf(t, row), t.cells[row]?.[column] ?? ""];
    batch(() => {
      writing.set(false);
      open.set({ line, column, was });
      draft.set(was);
    });
    // When the table and the field are laid out.
    setTimeout(() => {
      void cover(true);
      field?.focus();
      field?.setSelection(was.length);
    });
  };
  /** Closes the cell. With `back` the text has the keys again. */
  const leave = (keep: boolean, back: boolean) => {
    if (!open()) return;
    if (keep) commit();
    batch(() => (open.set(null), spotOfField.update((s) => ({ ...s, y: -10000 }))));
    if (back) editor?.focus();
    else props.onBlur?.();
  };
  /** To the next cell (1), the one before (-1), or the one below (0). */
  const go = (way: 1 | -1 | 0) => {
    commit();
    const o = open()!;
    const t = tableAt(o.line);
    if (!t) return leave(false, true);
    const [row, wide] = [rowOf(t, o.line), t.align.length];
    if (!way) return row + 1 < t.cells.length ? openCell(t, row + 1, o.column) : leave(true, true);
    const next = row * wide + o.column + way;
    if (next < 0) return;
    if (next >= t.cells.length * wide) alter(t, { do: "add_row", at: t.cells.length });
    openCell(tableAt(t.from)!, Math.floor(next / wide), next % wide);
  };
  /** After a change that was not made in the open cell: it shows the new text, or keeps what is typed. */
  const recheck = (outside = false) => {
    const o = open();
    if (!o) return;
    // A row that is gone at the end of its table: the one above it.
    const line = [o.line, o.line - 1].find((l) => cellAt(l, o.column) !== undefined);
    if (line === undefined) {
      const kept = outside && draft().trim() !== o.was ? draft().trim() : "";
      leave(false, true);
      // Nothing that was typed is lost when its table is.
      if (kept) put([...lines.text.slice(0, o.line), kept, ...lines.text.slice(o.line)].join("\n"));
      return;
    }
    const was = cellAt(line, o.column)!;
    batch(() => {
      if (draft() === o.was) draft.set(was);
      open.set({ line, column: o.column, was });
    });
    setTimeout(() => void cover());
  };
  cleanup(() => ((editor = undefined), commit()));

  const cellOpen = computed(() => !!open());
  const untouched = computed(() => !!open() && draft() === open()!.was);
  effect(() => {
    if (!cellOpen()) return;
    const bind = (keys: string, act: () => void) => keymap.bind(keys, () => untracked(act), ours);
    const off = [bind("tab", () => go(1)), bind("shift+tab", () => go(-1)), bind("enter", () => go(0)), bind("escape", () => leave(false, true))];
    return () => off.forEach((f) => f());
  });
  effect(() => {
    // The field takes back what is typed in it. When there is nothing, the document takes back its last step.
    if (!untouched()) return;
    const off = [keymap.bind("mod+z", () => editor?.run("undo"), ours), ...["mod+shift+z", "mod+y"].map((keys) => keymap.bind(keys, () => editor?.run("redo"), ours))];
    return () => off.forEach((f) => f());
  });

  const asked = signal<Asked | null>(null);
  const askAt = async (t: DocTable, row: number, column: number, page: { x: number; y: number }) => {
    leave(true, false);
    const from = (await around?.measure())?.pagePosition ?? { x: 0, y: 0 };
    asked.set({ at: { x: page.x - from.x, y: page.y - from.y }, row, column, table: tableAt(t.from) ?? t });
  };
  const showText = (t: DocTable) => {
    const start = { line: t.from, column: 0 };
    batch(() => (writing.set(true), carets.set([{ anchor: start, head: start }])));
    // When the menu is gone, which had the keys.
    setTimeout(() => (editor?.setSelections([{ anchor: start, head: start }]), editor?.focus()), 50);
  };

  const noteIn = (t: DocTable, row: number, column: number) => {
    if (!props.marks?.length) return undefined;
    const line = lineOf(t, row);
    const cell = cellsOf(lines.text[line] ?? "")[column];
    return cell && props.marks.find(({ from, to }) => (from.line < line || (from.line === line && from.column < cell.to)) && (to.line > line || (to.line === line && to.column > cell.from)));
  };
  const drawTable = (block: EditorBlock) => {
    const i = +block.id.slice("table-".length);
    let last = untracked(all)[i];
    const table = () => (last = all()[i] ?? last);
    return (
      <Table
        number={i}
        table={table()}
        shape={shape(table())}
        room={room()}
        scale={scale()}
        note={NOTE}
        noted={(row, column) => !!noteIn(table(), row, column)}
        onCell={(row, column, view) => view && cells.set(`${i} ${row} ${column}`, view)}
        onScroller={(s) => scrollers.set(i, s)}
        onMove={() => void cover()}
        onLink={(target) => props.onLink?.(target)}
        onOpen={(row, column) => {
          leave(true, false);
          const t = table();
          const note = noteIn(t, row, column);
          openCell(t, row, column);
          if (note) props.onPlace?.(note.from.line, note.from.column);
        }}
        onMenu={(row, column, e) => void askAt(table(), row, column, e.pagePosition)}
        onHeight={(height) => {
          const t = table();
          if (Math.abs(height - heightOf(t)) > 0.5) void holding(top, () => (heights.set(keyOf(t), height), measured.update((n) => n + 1), top));
          void cover();
        }}
      />
    );
  };
  const inTables: InTables = {
    cell: ({ from }) => {
      const t = drawn().find(({ table }) => has(table, from.line))?.table;
      if (!t) return undefined;
      const column = Math.max(0, cellsOf(lines.text[from.line]).findLastIndex((c) => c.from <= from.column));
      return Promise.all([viewOf(from.line, column)?.measure(), around?.measure()]).then(([cell, page]) => {
        if (!cell || !page) return null;
        const [y, height] = [cell.pagePosition.y, cell.bounds.size.height];
        if (y + height <= page.pagePosition.y || y >= page.pagePosition.y + page.bounds.size.height) return null;
        return { x: cell.pagePosition.x, y, width: cell.bounds.size.width, height };
      });
    },
    settle: commit,
  };

  // Enter and Tab in lists and quotes. The keys are ours only where they do something; elsewhere the editor has them.
  const change = (changes: Change[]) =>
    changes.length && editor!.edit(changes.map(({ line, from, to, text }) => ({ range: at(line, from, to), text })));
  const lone = () => (carets().length === 1 ? carets()[0] : null);
  const next = () => {
    const one = lone();
    if (!one || one.anchor.line !== one.head.line || one.anchor.column !== one.head.column) return null;
    const { line, column } = one.head;
    return lines.read[line]?.parts.some((p) => p.look === "block" || p.look === "rule") ? null : enter(lines.text, line, column);
  };
  const items = () => {
    const one = lone();
    if (!one) return null;
    const first = Math.min(one.anchor.line, one.head.line);
    const last = Math.max(one.anchor.line, one.head.line);
    for (let i = first; i <= last; i++)
      if (isItem(lines.text[i]) && !lines.read[i].parts.some((p) => p.look === "block" || p.look === "rule")) return { first, last };
    return null;
  };
  /** The empty line below cells typed by hand. */
  const below = () => {
    const one = lone();
    if (!one || one.anchor.line !== one.head.line) return null;
    const { line } = one.head;
    return line > 0 && !lines.text[line]?.trim() && isHead(lines.text, line - 1, lines.read) ? line : null;
  };
  const onEnter = computed(() => (version(), focused() && (!!next() || below() !== null)));
  const onTab = computed(() => (version(), focused() && !!items()));
  effect(() => {
    if (!onEnter()) return;
    return keymap.bind("enter", () => {
      const line = below();
      if (line !== null) {
        // The dashes make it a table, and the first row is there to type in.
        const dashes = dashesFor(lines.text[line - 1]);
        const rest = lines.text.slice(line + 1);
        put([...lines.text.slice(0, line), dashes, dashes.replaceAll("-", " "), ...(rest.length ? rest : [""])].join("\n"));
        // Below the table one goes on writing.
        const on = { line: line + 2, column: 0 };
        editor!.setSelections([{ anchor: on, head: on }]);
        const t = tableAt(line - 1);
        if (t) openCell(t, 1, 0);
        return;
      }
      const one = next();
      if (one) change([one]);
      else editor!.run("newline");
    }, ours);
  });
  effect(() => {
    if (!onTab()) return;
    const tab = (way: 1 | -1) => () => {
      const found = items();
      if (found) change(move(lines.text, found.first, found.last, way));
    };
    const off = [keymap.bind("tab", tab(1), ours), keymap.bind("shift+tab", tab(-1), ours)];
    return () => off.forEach((f) => f());
  });

  // Backspace and Delete beside a table would join a line that is there with one that nobody sees.
  const byTable = (way: 1 | -1) => {
    const one = lone();
    if (!one || one.anchor.line !== one.head.line || one.anchor.column !== one.head.column) return false;
    const { line, column } = one.head;
    if (column !== (way < 0 ? 0 : lines.text[line]?.length)) return false;
    // An empty line may go, unless it is the last one below a table.
    if (way < 0 && !lines.text[line] && line + 1 < lines.text.length) return false;
    return drawn().some(({ table }) => (way < 0 ? table.to === line - 1 : table.from === line + 1));
  };
  for (const [way, keys] of [[-1, "backspace"], [1, "delete"]] as const) {
    const on = computed(() => (version(), focused() && byTable(way)));
    effect(() => {
      if (!on()) return;
      const off = [keys, `mod+${keys}`].map((k) => keymap.bind(k, () => undefined, ours));
      return () => off.forEach((f) => f());
    });
  }

  let typedAt = 0;
  /** The cursor moved. Lines that a table hides are passed over; a table that somebody types in shows as text until it is left. */
  const moved = (selections: EditorSelection[]) => {
    const last = selections.at(-1);
    const into = last && drawn().find(({ table }) => has(table, last.head.line))?.table;
    if (into && last && !open()) {
      const { from, to } = into;
      const line = last.head.line;
      const was = carets().at(-1)?.head.line;
      const up = (was ?? 0) > line;
      const beyond = up ? from - 1 : to + 1;
      // The cursor stands in the row that stays without anybody having put it there: at first, and when the table is drawn again.
      const typing = Date.now() - typedAt < 60;
      if (!typing && line === stand(into).stays && (was === undefined || was === line)) return (carets.set(selections), props.onSelect?.(selections));
      if (typing || line === stand(into).stays || beyond < 0 || beyond >= lines.text.length) writing.set(true);
      else {
        const head = { line: beyond, column: up ? lines.text[beyond].length : 0 };
        const alone = has(into, last.anchor.line);
        return void editor?.setSelections([...selections.slice(0, -1), { anchor: alone ? head : last.anchor, head }]);
      }
    }
    carets.set(selections);
    if (writing() && !selections.some((s) => tableAt(s.head.line) || tableAt(s.anchor.line))) writing.set(false);
    props.onSelect?.(selections);
  };

  // How it was before the press now under way, for a press on a checkbox.
  let before = { at: 0, here: "", carets: [] as EditorSelection[], focused: false };
  const remember = () => {
    if (Date.now() - before.at > 60) before = { at: Date.now(), here: here(), carets: carets(), focused: focused() };
  };
  /** True when the press was for a box. */
  const pressed = (line: number, column: number) => {
    const box = lines.read[line]?.box;
    const state = Date.now() - before.at > 60 ? { here: here(), carets: carets(), focused: focused() } : before;
    if (!box || column < box.from || column >= box.to || isHere(line, state.here)) return false;
    const mark = lines.text[line].indexOf("[", box.from) + 1;
    editor!.edit([{ range: at(line, mark, mark + 1), text: box.done ? " " : "x" }]);
    // The cursor goes back to where it was: the press was for the box.
    if (state.carets.length) editor!.setSelections(state.carets);
    if (!state.focused) editor!.blur();
    return true;
  };

  // The editor asks for a definition only at a word. A link also opens at its spaces and slashes.
  const follow = (line: number, column: number) => {
    const link = linkAt(line, column);
    if (link) props.onLink?.(link.target);
  };

  const CellField = () => {
    const t = computed(() => (open() ? tableAt(open()!.line) : undefined));
    const head = () => t()?.from === open()?.line;
    const look = () => fieldLook(scale(), head(), t()?.align[open()?.column ?? 0] ?? "start");
    const most = () => Math.max(spotOfField().width, width() - spotOfField().x - 8);
    return (
      <Input
        ref={(r: InputRef) => (field = r)}
        multiline
        testID="cell-field"
        accessibilityLabel="Cell text"
        class={look().class}
        style={{ ...look().style, left: spotOfField().x, top: spotOfField().y, width: Math.min(most(), Math.max(spotOfField().width, widthOf(draft(), head(), scale()))), minHeight: spotOfField().height }}
        value={draft()}
        onChange={({ value }) => draft.set(value)}
        onBlur={() => leave(true, false)}
      />
    );
  };

  return (
    <View ref={(r: ViewRef) => (around = r)} class="flex-1 min-h-0 min-w-0 overflow-hidden" onLayout={({ bounds }) => width.set(bounds.size.width)}>
      <Editor
        ref={(r) => ((editor = r), props.onEditor?.(r, inTables), refold())}
        class="flex-1 text-foreground"
        accessibilityLabel={props.label ?? "Document text"}
        value={text()}
        decorations={decorations()}
        softWrap
        fontFamily="system-ui"
        fontSize={sized(15, scale())}
        lineHeight={sized(LINE, scale())}
        lineNumbers={false}
        folding
        foldRanges={[]}
        onFoldChange={({ folds: now }) => JSON.stringify(now) !== JSON.stringify(untracked(folds)) && refold()}
        blocks={blocks()}
        renderBlock={drawTable}
        indentGuides={false}
        autoClose={false}
        highlighting={false}
        gutterDecorationsWidth={INSET}
        classes={{ matchingBracket: "border-transparent", activeLine: "bg-transparent", foldMarker: "hidden", foldPlaceholder: "text-transparent" }}
        styles={{ gutter: { paddingLeft: Math.max(0, margin()), marginLeft: Math.min(0, margin()), paddingRight: 0 }, content: { paddingLeft: 0, paddingRight: side(), paddingTop: 36 } }}
        onChange={({ value }) => {
          if (value === text()) return void (given = []);
          if (given.includes(value)) return;
          typedAt = Date.now();
          batch(() => {
            take(value);
            if (focused() && carets().some((s) => tableAt(s.head.line))) writing.set(true);
          });
          recheck();
          said = crlf ? value.replace(/\n/g, "\r\n") : value;
          props.onChange(said);
        }}
        onSelectionChange={({ selections }) => (remember(), moved(selections))}
        onContextMenu={(e) => props.onMenu?.(e, () => editor?.focus())}
        onFocus={() => (remember(), focused.set(true))}
        onBlur={() => (focused.set(false), props.onBlur?.())}
        onScroll={() => (void seen(), void cover(), props.onMove?.())}
        onTextPress={({ clicks, position, modifiers }) => {
          if (clicks > 1) return;
          if (pressed(position.line, position.column)) return;
          if ((modifiers.control || modifiers.platform) && !modifiers.alt) follow(position.line, position.column);
          else if (!modifiers.shift) props.onPlace?.(position.line, position.column);
        }}
        onDefinitionRequest={(e) => {
          const link = linkAt(e.position.line, e.position.column);
          if (link && e.trigger === "hover") editor?.presentDefinitionLink(e.id, at(e.position.line, link.from, link.to));
        }}
      />
      {cellOpen() ? <CellField /> : null}
      <TableMenu
        asked={asked()}
        onClose={() => asked.set(null)}
        onChange={(what) => asked() && alter(asked()!.table, what)}
        onCopy={() => asked() && void Clipboard.writeText(toCsv(asked()!.table))}
        onText={() => asked() && showText(asked()!.table)}
      />
    </View>
  );
}
