// The Markdown editor: the text looks formatted while you type, and its marks show only on the line with the cursor.
import { computed, effect, keymap, signal, untracked, View } from "nsh";
import { Editor, type EditorContextMenuEvent, type EditorDecoration, type EditorRef, type EditorSelection } from "nsh/base";
import { Lines, type Look } from "./markdown-lines";
import type { Stretch } from "./point";
import { type Change, enter, isItem, move } from "./markdown-lists";

// The sizes here are for look.text at 14. Others are scaled from them.
const COLUMN = 590; // About 64 characters of 15 pixels.
const INSET = 16; // From the coloured edge of a quote to its text.
const AROUND = 200; // In a long document, how many lines above and below the view are formatted.
const CODE = "ui-monospace";
// Yellow for the marks and what must be, red for what to avoid.
const HOT = "text-amber-600 dark:text-[#ffcf3f]";
const sized = (points: number, scale: number) => Math.round(points * scale);
const box = (scale: number) => `h-[${sized(15, scale)}px] w-[${sized(15, scale)}px] mr-2 items-center justify-center rounded-[4px] border text-[${sized(11, scale)}px] font-bold`;

/** Words with a note. */
export const NOTE = "bg-[#ffcf3f]/15 underline decoration-2 decoration-[#ffcf3f] underline-offset-[3px]";

/** A background behind whole rows. It starts in the margin, where a quote has its coloured edge. */
const behind = (color: string, edge = "") => ({ lineClass: `right-[-${INSET}px] ${color}`, gutter: { class: `${color} ${edge}` } });
// The row itself has the size too. Otherwise nsh sets its letters now on the line of 15 pixel text, now on their own.
const heading = (fontSize: number) => ({ fontSize, fontWeight: 700 as const, lineClass: `text-[${fontSize}px]` });

/** How everything looks in text of this size: 1 is the size it was made for. */
const looks = (scale: number): Record<Look | "row", Omit<EditorDecoration, "range">> => ({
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
  quote: behind("bg-transparent", "border-l-[3px] border-muted-foreground/50"),
  must: behind("bg-[#ffcf3f]/10", "border-l-[3px] border-[#ffcf3f]"),
  avoid: behind("bg-[#e58a7f]/10", "border-l-[3px] border-[#e58a7f]"),
  mustTitle: { label: "Must", labelClass: `font-bold ${HOT}` },
  avoidTitle: { label: "Avoid", labelClass: "font-bold text-red-600 dark:text-[#e58a7f]" },
  rule: { lineClass: "right-0 border-b border-border" },
  block: { fontFamily: CODE, fontSize: sized(13, scale), ...behind("bg-foreground/5") },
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
  return (parts: { look: Look | "row"; range: EditorDecoration["range"] }[], scale: number) => {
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
  /** The editor, once it is there. */
  onEditor?: (editor: EditorRef) => void;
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
  let said = untracked(() => props.text);
  let crlf = said.includes("\r\n");
  const text = signal(plain(said));
  const version = signal(0);
  lines.take(text());

  const width = signal(0);
  const scale = () => props.scale ?? 1;
  const side = computed(() => Math.max(24, Math.round((width() - COLUMN * scale()) / 2)));
  const focused = signal(false);
  const carets = signal<EditorSelection[]>([]);
  // The lines that show their marks, as text so that moving within a line changes nothing.
  const here = computed(() =>
    focused() ? carets().map(({ anchor, head }) => `${Math.min(anchor.line, head.line)}-${Math.max(anchor.line, head.line)}`).join() : "",
  );
  // The lines that are formatted. The rest of a long document only gets its headings, so that heights stay right.
  const near = signal({ from: 0, to: AROUND * 2 });
  const isHere = (line: number, spans: string) => spans.split(",").some((s) => s && line >= +s.split("-")[0] && line <= +s.split("-")[1]);

  const decorations = computed(() => {
    version();
    const spans = here() ? here().split(",").map((s) => s.split("-").map(Number)) : [];
    const parts: Parameters<typeof place>[0] = [{ look: "row", range: { start: { line: 0, column: 0 }, end: { line: lines.text.length, column: 0 } } }];
    const { from, to } = near();
    for (let line = from; line < Math.min(to, lines.read.length); line++) {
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
    text.set(value);
    version.update((v) => v + 1);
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
    const old = text();
    if (!editor) return void take(value);
    const most = Math.min(old.length, value.length);
    let a = 0;
    while (a < most && old[a] === value[a]) a++;
    let z = 0;
    while (z < most - a && old[old.length - 1 - z] === value[value.length - 1 - z]) z++;
    // Two units make up an emoji: never cut between them.
    if (a && old.charCodeAt(a - 1) >> 10 === 0x36) a--;
    if (z && old.charCodeAt(old.length - z) >> 10 === 0x37) z--;
    const held = top;
    await holding(held, () => {
      editor!.edit([{ range: { start: spot(old, a), end: spot(old, old.length - z) }, text: value.slice(a, value.length - z) }]);
      const { first, was, now } = take(value);
      return first + was <= held ? held + now - was : held;
    });
    void seen();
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
  const onEnter = computed(() => (version(), focused() && !!next()));
  const onTab = computed(() => (version(), focused() && !!items()));
  const ours = { when: "always", repeat: true, forFocus: true, overFocused: true } as const;
  effect(() => {
    if (!onEnter()) return;
    return keymap.bind("enter", () => {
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

  return (
    <View class="flex-1 min-h-0 min-w-0" onLayout={({ bounds }) => width.set(bounds.size.width)}>
      <Editor
        ref={(r) => ((editor = r), props.onEditor?.(r))}
        class="flex-1 text-foreground"
        accessibilityLabel={props.label ?? "Document text"}
        value={text()}
        decorations={decorations()}
        softWrap
        fontFamily="system-ui"
        fontSize={sized(15, scale())}
        lineHeight={sized(25, scale())}
        lineNumbers={false}
        folding={false}
        indentGuides={false}
        autoClose={false}
        highlighting={false}
        gutterDecorationsWidth={INSET}
        classes={{ matchingBracket: "border-transparent", activeLine: "bg-transparent" }}
        styles={{ gutter: { paddingLeft: side() - INSET, paddingRight: 0 }, content: { paddingLeft: 0, paddingRight: side(), paddingTop: 36 } }}
        onChange={({ value }) => {
          if (value === text()) return;
          take(value);
          said = crlf ? value.replace(/\n/g, "\r\n") : value;
          props.onChange(said);
        }}
        onSelectionChange={({ selections }) => (remember(), carets.set(selections), props.onSelect?.(selections))}
        onContextMenu={(e) => props.onMenu?.(e, () => editor?.focus())}
        onFocus={() => (remember(), focused.set(true))}
        onBlur={() => (focused.set(false), props.onBlur?.())}
        onScroll={() => (void seen(), props.onMove?.())}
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
    </View>
  );
}
