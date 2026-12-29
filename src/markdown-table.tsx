// A table of a document, drawn as one: a block of the editor in markdown.tsx, in place of the lines that it hides.
import { computed, type ContextMenuEvent, OffscreenCanvas, type Point, Scroll, type ScrollRef, Text, View, type ViewRef } from "nsh";
import { Menu } from "nsh/base";
import { type Look, readCell } from "./markdown-lines";
import type { Change, DocTable } from "./markdown-tables";
import { Item, POPUP } from "./ui";

// The sizes here are for look.text at 14, as in markdown.tsx.
const LETTERS = 14;
const ROW = 20; // One line of text in a cell.
const PAD = { x: 10, y: 6 };
const LEAST = 48;
const MOST = 320;
const WORD = 160; // A longer word may break when there is no room.
const ROUND = 6; // Free above and below the table.

const LOOKS: Partial<Record<Look, string>> = {
  bold: "font-bold",
  italic: "italic",
  strike: "line-through text-muted-foreground",
  code: "bg-foreground/10",
  link: "underline decoration-[#ffcf3f] underline-offset-[3px]",
};
type Span = { text: string; class: string; bold: boolean; code: boolean; link?: string };

const known = new Map<string, Span[]>();
/** A cell's text without its marks, in pieces that look the same. */
export function spansOf(text: string): Span[] {
  const had = known.get(text);
  if (had) return had;
  const { parts, links } = readCell(text);
  const away = parts.filter((p) => p.only !== "here" && p.to > p.from);
  const edges = [...new Set([0, text.length, ...away.flatMap((p) => [p.from, p.to])])].sort((a, b) => a - b);
  const spans: Span[] = [];
  for (let i = 0; i + 1 < edges.length; i++) {
    const [a, b] = [edges[i], edges[i + 1]];
    const on = away.filter((p) => p.from <= a && p.to >= b);
    if (on.some((p) => p.look === "hide")) continue;
    spans.push({
      text: text.slice(a, b),
      class: on.map((p) => LOOKS[p.look] ?? "").join(" "),
      bold: on.some((p) => p.look === "bold"),
      code: on.some((p) => p.look === "code"),
      link: links.find((l) => l.from <= a && l.to >= b)?.target,
    });
  }
  if (known.size > 5000) known.clear();
  known.set(text, spans);
  return spans;
}

let canvas: ReturnType<OffscreenCanvas["getContext"]> | undefined;
const widths = new Map<string, number>();
/** How wide a text is at the size that everything here is made for. */
function wide(text: string, bold: boolean, code = false) {
  const key = `${bold ? "b" : "n"}${code ? "c" : "t"}${text}`;
  let width = widths.get(key);
  if (width === undefined) {
    canvas ??= new OffscreenCanvas(1, 1).getContext("2d")!;
    canvas.font = `${bold ? 700 : 400} ${LETTERS}px ${code ? "ui-monospace" : "system-ui"}`;
    width = canvas.measureText(text).width;
    if (widths.size > 20000) widths.clear();
    widths.set(key, width);
  }
  return width;
}
const across = (text: string, head: boolean) => spansOf(text).reduce((n, s) => n + wide(s.text, head || s.bold, s.code), 0);

/** The width of a field for this text: a narrow column gives it some room to type in. */
export const widthOf = (text: string, head: boolean, scale: number) => Math.min(WORD, Math.max(LEAST, Math.ceil(wide(text, head)) + 2 * PAD.x + 6)) * scale;

export type Shape = { columns: number[]; width: number; height: number };
/** How tall a table is when nothing in it can need a second line, which its letters alone tell. Many tables are placed that way at once. */
export function plainHeight(table: DocTable, room: number, scale: number): number | undefined {
  const longest = table.cells[0].map((_, c) => table.cells.reduce((n, row) => Math.max(n, row[c].length), 0));
  // No usual letter is wider than this on average, not in a font for code either.
  const wide = longest.map((n) => n * 10 + 2 * PAD.x);
  if (wide.some((w) => w > MOST) || wide.reduce((n, w) => n + Math.max(LEAST, w), 2) > room / scale) return undefined;
  return Math.ceil((2 + 2 * ROUND + table.cells.length - 1 + table.cells.length * (ROW + 2 * PAD.y)) * scale);
}
/** How wide the columns are in this room, and about how tall the table is with them. */
export function shapeOf(table: DocTable, room: number, scale: number): Shape {
  const all = room / scale - 2; // Without its edge.
  const need = table.cells[0].map((_, c) => Math.min(MOST, Math.max(LEAST, ...table.cells.map((row, r) => Math.ceil(across(row[c], !r)) + 2 * PAD.x + 1))));
  const sum = (list: number[]) => list.reduce((n, w) => n + w, 0);
  let columns = need;
  if (sum(need) > all) {
    // The widest give way first, but no column gets narrower than its longest word.
    const least = need.map((w, c) => {
      const words = table.cells.flatMap((row, r) => spansOf(row[c]).flatMap((s) => s.text.split(/\s+/).map((t) => wide(t, !r || s.bold, s.code))));
      return Math.min(w, Math.max(LEAST, Math.min(WORD, Math.ceil(Math.max(0, ...words)) + 2 * PAD.x + 2)));
    });
    const under = (most: number) => need.map((w, c) => Math.max(least[c], Math.min(w, most)));
    let [low, high] = [0, MOST];
    while (high - low > 0.5) {
      const middle = (low + high) / 2;
      if (sum(under(middle)) > all) high = middle;
      else low = middle;
    }
    columns = under(low).map(Math.floor);
  }
  let height = 2 + 2 * ROUND + table.cells.length - 1;
  table.cells.forEach((row, r) => {
    const lines = row.map((text, c) => {
      const line = columns[c] - 2 * PAD.x;
      const long = across(text, !r);
      // Words seldom fill a line. It is measured when the table is drawn.
      return long <= line + 1 ? 1 : Math.ceil((long * 1.08) / line);
    });
    height += Math.max(1, ...lines) * ROW + 2 * PAD.y;
  });
  return { columns: columns.map((w) => w * scale), width: (sum(columns) + 2) * scale, height: Math.ceil(height * scale) };
}

export type TableProps = {
  /** Which of the document's tables it is, from 0. */
  number: number;
  table: DocTable;
  shape: Shape;
  room: number;
  scale: number;
  /** Whether a cell has words with a note. */
  noted: (row: number, column: number) => boolean;
  note: string;
  onCell: (row: number, column: number, view: ViewRef | null) => void;
  onOpen: (row: number, column: number) => void;
  onLink: (target: string) => void;
  onMenu: (row: number, column: number, e: ContextMenuEvent) => void;
  /** How tall it turned out to be. */
  onHeight: (height: number) => void;
  /** It scrolled sideways, which it can when even its narrowest columns do not fit. */
  onMove: () => void;
  onScroller: (scroller: ScrollRef) => void;
};

const SIDE = { start: "text-left", center: "text-center", end: "text-right" };

export function Table(props: TableProps) {
  const px = (n: number) => n * props.scale;
  const rows = computed(() => props.table.cells.map((_, r) => r), { equals: (a, b) => a.length === b.length });
  const columns = computed(() => props.table.align.map((_, c) => c), { equals: (a, b) => a.length === b.length });
  const wider = computed(() => props.shape.width > props.room);
  const Cell = ({ r, c }: { r: number; c: number }) => {
    const text = computed(() => props.table.cells[r]?.[c] ?? "");
    const press = (e: { modifiers: { control: boolean; platform: boolean } }, link?: string) => {
      if (link && (e.modifiers.control || e.modifiers.platform)) props.onLink(link);
      else props.onOpen(r, c);
    };
    return (
      <View
        ref={(v: ViewRef) => props.onCell(r, c, v)}
        testID={`cell-${props.number}-${r}-${c}`}
        role={r ? "cell" : "columnheader"}
        accessibilityLabel={text() || "Empty cell"}
        focusable={false}
        style={{ width: props.shape.columns[c] ?? 0, paddingHorizontal: px(PAD.x), paddingVertical: px(PAD.y), cursor: "text" }}
        onPress={(e) => press(e)}
        onContextMenu={(e) => props.onMenu(r, c, e)}
      >
        <Text
          class={`text-foreground ${r ? "" : "font-semibold"} ${SIDE[props.table.align[c] ?? "start"]} ${props.noted(r, c) ? props.note : ""}`}
          style={{ fontSize: px(LETTERS), lineHeight: px(ROW), minHeight: px(ROW) }}
        >
          {spansOf(text()).map((s) => {
            const style = s.code ? { fontFamily: "ui-monospace" } : {};
            return s.link ? <Text class={s.class} style={style} onPress={(e) => press(e, s.link)}>{s.text}</Text> : <Text class={s.class} style={style}>{s.text}</Text>;
          })}
        </Text>
      </View>
    );
  };
  const Rows = () => (
    <View class="rounded-lg border border-border overflow-hidden" style={{ width: props.shape.width }}>
      {rows().map((r) => (
        <View role="row" class={`flex-row ${r ? "border-t border-border" : "bg-card"}`}>
          {columns().map((c) => <Cell r={r} c={c} />)}
        </View>
      ))}
    </View>
  );
  return (
    <View class="absolute left-0 right-0 top-0" role="table" accessibilityLabel="Table" testID={`table-${props.number}`} style={{ paddingVertical: px(ROUND) }} onLayout={({ bounds }) => props.onHeight(bounds.size.height)}>
      {wider() ? <Scroll horizontal ref={props.onScroller} onScroll={props.onMove}><Rows /></Scroll> : <Rows />}
    </View>
  );
}

/** How a field over a cell has to look, to look like the cell. */
export const fieldLook = (scale: number, head: boolean, align: "start" | "center" | "end") => ({
  class: `absolute z-10 rounded-[3px] ${head ? "bg-card font-semibold" : "bg-background"} text-foreground ${SIDE[align]} outline-2 outline-ring`,
  style: { fontSize: LETTERS * scale, lineHeight: ROW * scale, paddingHorizontal: PAD.x * scale, paddingVertical: PAD.y * scale },
});

export type Asked = { at: Point; row: number; column: number; table: DocTable };
/** The right click menu of a cell. */
export function TableMenu(props: { asked: Asked | null; onChange: (what: Change) => void; onCopy: () => void; onText: () => void; onClose: () => void }) {
  const act = (what: (a: Asked) => Change) => () => props.asked && props.onChange(what(props.asked));
  return (
    <Menu
      popupClass={POPUP}
      open={!!props.asked}
      onOpenChange={({ open }) => !open && props.onClose()}
      offset={0}
      class="absolute w-px h-px"
      style={{ left: props.asked?.at.x ?? 0, top: props.asked?.at.y ?? 0, pointerEvents: "none" }}
      trigger={<View class="w-px h-px" />}
    >
      <Item label="Row above" onSelect={act((a) => ({ do: "add_row", at: a.row }))} />
      <Item label="Row below" onSelect={act((a) => ({ do: "add_row", at: a.row + 1 }))} />
      <Item label="Remove row" onSelect={act((a) => ({ do: "remove_row", at: a.row }))} />
      <Line />
      <Item label="Column left" onSelect={act((a) => ({ do: "add_column", at: a.column }))} />
      <Item label="Column right" onSelect={act((a) => ({ do: "add_column", at: a.column + 1 }))} />
      <Item label="Remove column" onSelect={act((a) => ({ do: "remove_column", at: a.column }))} />
      <Line />
      <Item label="Align left" onSelect={act((a) => ({ do: "align", column: a.column, to: "start" }))} />
      <Item label="Align middle" onSelect={act((a) => ({ do: "align", column: a.column, to: "center" }))} />
      <Item label="Align right" onSelect={act((a) => ({ do: "align", column: a.column, to: "end" }))} />
      <Line />
      <Item label="Copy as CSV" onSelect={props.onCopy} />
      <Item label="Show as text" onSelect={props.onText} />
    </Menu>
  );
}
const Line = () => <View class="h-px mx-1 my-1 bg-border" />;
