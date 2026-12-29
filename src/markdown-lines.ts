// Reads Markdown one line at a time: which parts look different, which marks hide, where the links are.

/** The looks a part of a line can have. markdown.tsx draws them. */
export type Look =
  | "h1" | "h2" | "h3" | "h4" | "mark" | "hide" | "bold" | "italic" | "strike" | "code" | "link" | "number" | "bullet" | "todo" | "done" | "doneText"
  | "quote" | "must" | "avoid" | "mustTitle" | "avoidTitle" | "rule" | "block" | "table" | "faint" | "note";
/** A part of a line. `only`: just while the cursor is on the line, or just while it is away. */
export type Part = { look: Look; from: number; to: number; only?: "here" | "away" };
export type Line = { parts: Part[]; links: { from: number; to: number; target: string }[]; box?: { from: number; to: number; done: boolean }; heading?: Part; before: State; after: State };
/** What the lines above have started: a code block (its fence), a quote, a callout, the settings at the top. */
export type State = string;

const TOKEN =
  /\\[!-/:-@[-`{-~]|(`+)(?!`)(.+?)(?<!`)\1(?!`)|!?\[\[([^[\]|\n]+)(?:\|([^[\]\n]+))?\]\]|!?\[([^\]\n]*)\]\(([^()\s]*(?:\([^()\s]*\)[^()\s]*)*)(?:\s+"[^"\n]*")?\)|(\*\*|__)(?=\S)(.+?)(?<=\S)\7(?!\*)|~~(?=\S)(.+?)(?<=\S)~~|([*_])(?![\s*_])(.+?)(?<![\s*_])\10(?!\10)|https?:\/\/[^\s<>)\]]+[^\s<>)\].,;:!?'"]/g;
const isWord = (c: string | undefined) => !!c && /[\p{L}\p{N}_]/u.test(c);

/** Bold, links and the like between two places of a line. In a table nothing hides, so the columns stay in line. */
function inline(text: string, from: number, to: number, line: Line, keep = false) {
  const { parts, links } = line;
  const mark = (a: number, b: number) => {
    if (b <= a) return;
    parts.push({ look: keep ? "faint" : "mark", from: a, to: b, only: keep ? undefined : "here" });
    if (!keep) parts.push({ look: "hide", from: a, to: b, only: "away" });
  };
  const wrap = (look: Look, a: number, b: number, size: number, deeper = true) => {
    mark(a, a + size);
    parts.push({ look, from: a + size, to: b - size });
    mark(b - size, b);
    if (deeper) inline(text, a + size, b - size, line, keep);
  };
  const find = new RegExp(TOKEN);
  find.lastIndex = from;
  const part = text.slice(0, to);
  for (let m = find.exec(part); m; m = find.exec(part)) {
    const a = m.index;
    const b = a + m[0].length;
    if (m[0][0] === "\\") mark(a, a + 1);
    else if (m[1]) wrap("code", a, b, m[1].length, false);
    else if (m[3] !== undefined || m[6] !== undefined) {
      const open = (m[0][0] === "!" ? 1 : 0) + (m[3] !== undefined ? 2 : 1);
      const named = m[3] !== undefined ? (m[4] !== undefined ? open + m[3].length + 1 : open) : open;
      const size = m[3] !== undefined ? (m[4] ?? m[3]).length : m[5].length;
      links.push({ from: a, to: b, target: (m[3] ?? m[6]).trim() });
      // A link without a name shows as it is: there would be nothing left to click.
      if (!size) parts.push({ look: "link", from: a, to: b });
      else {
        mark(a, a + named);
        parts.push({ look: "link", from: a + named, to: a + named + size });
        mark(a + named + size, b);
        if (m[3] === undefined) inline(text, a + named, a + named + size, { ...line, links: [] }, keep);
      }
    } else if (m[7] || m[10]) {
      const sign = m[7] ?? m[10];
      // snake_case is a word, not italics.
      if (sign[0] === "_" && (isWord(text[a - 1]) || isWord(text[b]))) find.lastIndex = a + sign.length;
      else wrap(m[7] ? "bold" : "italic", a, b, sign.length);
    } else if (m[9] !== undefined) wrap("strike", a, b, 2);
    else {
      links.push({ from: a, to: b, target: m[0] });
      parts.push({ look: "link", from: a, to: b });
    }
  }
}

/** What stands in a cell of a table: bold, links and the like, and nothing that only the start of a line can be. */
export function readCell(text: string): Line {
  const line: Line = { parts: [], links: [], before: "", after: "" };
  inline(text, 0, text.length, line);
  return line;
}

export function readLine(text: string, before: State): Line {
  const line: Line = { parts: [], links: [], before, after: "" };
  const { parts } = line;
  const end = text.length;
  const all = (look: Look) => parts.push({ look, from: 0, to: end });
  const swap = (look: Look, from: number, to: number) => parts.push({ look: "mark", from, to, only: "here" }, { look, from, to, only: "away" });

  if (before === "settings" || before === "top") {
    all("block"), all("faint");
    line.after = before === "top" || text !== "---" ? "settings" : "";
    return line;
  }
  if (before.startsWith("`") || before.startsWith("~")) {
    all("block");
    const closes = text.trim().startsWith(before) && !text.trim().slice(before.length).replaceAll(before[0], "");
    if (closes) all("faint"), swap("hide", 0, end);
    line.after = closes ? "" : before;
    return line;
  }
  const fence = /^\s*(`{3,}(?=[^`]*$)|~{3,})/.exec(text);
  if (fence) {
    all("block"), all("faint"), swap("hide", 0, fence[0].length);
    line.after = fence[1];
    return line;
  }

  let at = 0;
  const quote = /^(?:\s{0,3}>[ \t]?)+/.exec(text);
  if (quote) {
    at = quote[0].length;
    const called = /^\[!(must|avoid)\]/i.exec(text.slice(at));
    const kind = called ? (called[1].toLowerCase() as "must" | "avoid") : before === "must" || before === "avoid" ? before : "quote";
    line.after = kind;
    all(kind);
    swap("hide", 0, at);
    if (called) {
      swap(`${kind as "must" | "avoid"}Title`, at, at + called[0].length);
      at += called[0].length;
    }
  }

  const rest = text.slice(at);
  const heading = /^\s{0,3}(#{1,6})(?:\s+|$)/.exec(rest);
  if (heading) {
    line.heading = { look: `h${Math.min(4, heading[1].length)}` as Look, from: at, to: end };
    parts.push(line.heading);
    // An empty heading keeps its marks: hidden, the line would look empty.
    if (at + heading[0].length < end) swap("hide", at, at + heading[0].length);
    at += heading[0].length;
  } else if (/^\s{0,3}([-*_])\s*(?:\1\s*){2,}$/.test(rest)) {
    parts.push({ look: "rule", from: at, to: end, only: "away" });
    swap("hide", at, end);
    return line;
  } else if (/^\s*\|.*\|\s*$/.test(rest)) {
    all("table");
    if (/^[\s|:-]+$/.test(rest)) all("faint");
    else inline(text, at, end, line, true);
    return line;
  } else {
    const item = /^(\s*)(?:([-*+])|(\d{1,9}[.)]))(?:(\s+)(\[[ xX]\])(?=\s|$)|(?=\s))/.exec(rest);
    if (item) {
      const from = at + item[1].length;
      at += item[0].length;
      if (item[5]) {
        const done = item[5] !== "[ ]";
        line.box = { from, to: at, done };
        swap(done ? "done" : "todo", from, at);
        if (done) parts.push({ look: "doneText", from: Math.min(at + 1, end), to: end });
      } else if (item[2]) swap("bullet", from, at);
      else parts.push({ look: "number", from, to: at });
    }
  }
  inline(text, at, end, line);
  return line;
}

/** Reads a whole text, and after an edit only the lines that changed. */
export class Lines {
  text: string[] = [];
  read: Line[] = [];
  private tall: number[] | null = null;

  /** The lines with a heading. */
  headings() {
    if (!this.tall) {
      this.tall = [];
      for (let i = 0; i < this.read.length; i++) if (this.read[i].heading) this.tall.push(i);
    }
    return this.tall;
  }

  /** Takes the new text. Gives the first changed line, and how many lines stood there before and stand there now. */
  take(value: string) {
    const next = value.split("\n");
    const old = this.text;
    const most = Math.min(old.length, next.length);
    // The settings of a document stand between two lines of --- at its very top.
    const start = next[0] === "---" && /^[\w-]+\s*:/.test(next[1] ?? "") ? "top" : "";
    let first = 0;
    if (this.read[0]?.before === start) while (first < most && old[first] === next[first]) first++;
    let same = 0;
    while (same < most - first && old[old.length - 1 - same] === next[next.length - 1 - same]) same++;
    const was = old.length - same - first;
    const now = next.length - same - first;
    const read = this.read.slice(0, first);
    let state = first ? read[first - 1].after : start;
    let i = first;
    // On past the change while it still matters below, as an opened code block does.
    for (; i < next.length; i++) {
      const kept = i >= first + now ? this.read[i - now + was] : null;
      if (kept?.before === state) break;
      read.push(readLine(next[i], state));
      state = read[i].after;
    }
    this.text = next;
    this.read = read.concat(this.read.slice(i - now + was));
    this.tall = null;
    return { first, was, now };
  }
}
