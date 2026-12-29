// What a file looks like in a pane: a document, code, a picture, or a card for the rest.
import { cleanup, computed, effect, type JSX, openUrl, type Point, signal, Text, untracked, View, type ViewRef } from "nsh";
import { DataTable, Editor, type EditorContextMenuEvent, type EditorRef } from "nsh/base";
import { openOutside } from "./files";
import { CopyMenu } from "./hand-over";
import { Icon } from "./icons";
import { isMapText, mapOf, showMap, showMapText } from "./map.ts";
import { MapMistake, MapPage, ShowMenu } from "./map.tsx";
import { type InTables, MarkdownEditor, NOTE } from "./markdown";
import { follow, holdText, marksIn, reveal, showAt } from "./notes.ts";
import { markWords, type Stretch } from "./point";
import { setting } from "./settings";
import { cellsOf, infoOf, type OpenText, reloadText, saveText, textOf, typed } from "./studio";
import { closeGone, followLink, goal, inFront, kindOf, nameOf, open, openAsText } from "./tabs";
import { Button, Conflict } from "./ui";

/** Where the cursor is in a code file. */
export const caret = signal<{ path: string; line: number; column: number } | null>(null);

/** Lets the box of a note stand beside the words of a text, as far as they can be seen, and goes to a line that is wanted. */
function hold(path: string, editor: EditorRef, tables?: InTables) {
  holdText(path, async ({ from, to }: Stretch) => {
    const cell = tables?.cell({ from, to });
    if (cell) return cell;
    const seen = await editor.visibleRange();
    const rows = (await editor.rangeBounds({ start: from, end: to })).filter((r) => r.bounds.size.width > 0);
    // The rows out of view have places too, above or below the page.
    const here = to.line < seen.start.line || from.line > seen.end.line ? [] : rows.filter((r) => r.bounds.origin.y + r.bounds.size.height > 0);
    if (!here.length) return null;
    const [xs, ys] = [here.map((r) => r.pageBounds.origin.x), here.map((r) => r.pageBounds.origin.y)];
    const [x, y] = [Math.min(...xs), Math.min(...ys)];
    return { x, y, width: Math.max(...here.map((r, i) => xs[i] + r.pageBounds.size.width)) - x, height: Math.max(...here.map((r, i) => ys[i] + r.pageBounds.size.height)) - y };
  });
}

/** The size of the text that everything here was made for. */
const USUAL = 14;

function Code(props: { file: OpenText; onMenu: OnMenu }) {
  const t = props.file;
  let editor: EditorRef | undefined;
  let first = true;
  effect(() => {
    const text = t.given();
    if (!first) editor?.setValue(text);
    first = false;
  });
  effect(() => {
    const to = goal();
    if (to?.path !== t.path) return;
    // Later, when the text is in front and has its size.
    setTimeout(() => {
      goal.set(null);
      const at = { line: to.line - 1, column: Math.max(0, to.column - 1) };
      editor?.setSelections([{ anchor: at, head: at }]);
      editor?.scrollToLine(at.line);
      editor?.focus();
    }, 50);
  });
  return (
    <Editor
      ref={(r: EditorRef) => ((editor = r), hold(t.path, r))}
      class="flex-1"
      accessibilityLabel="File text"
      decorations={marksIn(t.path).map(({ at }) => ({ range: { start: at.from, end: at.to }, class: NOTE }))}
      onTextPress={({ clicks, position, modifiers }) => clicks === 1 && !modifiers.shift && !modifiers.control && !modifiers.platform && showAt(t.path, position)}
      onScroll={() => void follow()}
      defaultValue={untracked(() => t.text())}
      language={nameOf(t.path)}
      fontSize={setting<number>("look.text")}
      lineHeight={Math.round((setting<number>("look.text") * 22) / USUAL)}
      onChange={({ value }) => typed(t, value)}
      onSelectionChange={({ selections }) => {
        markWords(t.path, selections);
        if (selections[0]) caret.set({ path: t.path, line: selections[0].head.line + 1, column: selections[0].head.column + 1 });
      }}
      onBlur={() => saveText(t)}
      onContextMenu={(e) => props.onMenu(e, () => editor?.focus())}
    />
  );
}

/** A CSV as rows and columns, to look at. Changing it is done in its text for now. */
function Table(props: { file: OpenText }) {
  const cells = computed(() => cellsOf(props.file.text()));
  const columns = computed(() =>
    (cells()[0] ?? []).map((title, i) => {
      const some = cells().slice(1, 101).map((row) => row[i]).filter(Boolean);
      return {
        key: String(i),
        title,
        width: Math.min(320, Math.max(64, 40 + 8 * Math.max(title.length, ...some.map((c) => c.length)))),
        align: some.length && some.every((c) => Number.isFinite(Number(c))) ? ("end" as const) : ("start" as const),
      };
    }),
  );
  return (
    <DataTable
      class="flex-1 min-h-0"
      testID="table"
      accessibilityLabel="Table"
      columns={columns()}
      data={cells().slice(1)}
      rowHeight={28}
      cellSelectable
      movableColumns={false}
      classes={{ headerCell: "px-3 font-semibold text-foreground", cell: "px-3 text-foreground", row: "border-b border-border", rowHeader: "text-muted-foreground" }}
      empty={<Text class="p-4 text-sm text-muted-foreground">No rows yet.</Text>}
    />
  );
}

type OnMenu = (e: EditorContextMenuEvent, back?: () => void) => void;
/** A text with its right click menu. What is selected in it is forgotten when it goes. */
function Words(props: { path: string; children: (onMenu: OnMenu) => JSX.Element }) {
  const path = untracked(() => props.path);
  cleanup(() => (holdText(path, null), void setTimeout(() => markWords(path))));
  let around: ViewRef | undefined;
  let back: (() => void) | undefined;
  const at = signal<Point | null>(null);
  const menu = async (e: EditorContextMenuEvent) => {
    if (inFront() !== path) open(path);
    const from = (await around?.measure())?.pagePosition ?? { x: 0, y: 0 };
    at.set({ x: e.x - from.x, y: e.y - from.y });
  };
  return (
    <View ref={(r: ViewRef) => (around = r)} class="flex-1 min-h-0">
      {props.children((e, editor) => ((back = editor), void menu(e)))}
      <CopyMenu at={at()} onClose={() => (at.set(null), setTimeout(() => back?.()))} />
    </View>
  );
}

/** A file made of text. It keeps its undo steps while its tab is open. */
export function TextPage(props: { path: string }) {
  const t = textOf(props.path)!;
  // Asked once: a new list of files must not build the editor again, which would bring back older text.
  const doc = untracked(() => kindOf(t.path) === "doc");
  const table = untracked(() => ["table", "tiles"].includes(kindOf(t.path)));
  const map = untracked(() => kindOf(t.path) === "map");
  /** A table is shown as one until its text is asked for, or a place in it. A map too. */
  const cells = signal(table);
  if (map) untracked(() => (!mapOf(t.path) ? showMap(t.path) : undefined));
  const drawn = computed(() => map && !!mapOf(t.path) && !isMapText(t.path));
  const asText = () => {
    // The editor is built anew, from what is there now.
    t.given.set(t.text());
    if (map) showMapText(t.path);
    else cells.set(false);
  };
  effect(() => {
    // Later, because it changes a signal itself.
    if ((table || map) && goal()?.path === t.path && untracked(() => (map ? drawn() : cells()))) setTimeout(asText);
  });
  // A tab that moved to the other side starts from what was typed, not from the file.
  t.given.set(untracked(() => t.text()));
  let page: EditorRef | undefined;
  cleanup(() => (t.settle = undefined));
  const marks = computed(() => (doc ? marksIn(t.path).map((m) => m.at) : []), { equals: (a, b) => JSON.stringify(a) === JSON.stringify(b) });
  effect(() => {
    const to = reveal();
    if (!doc || to?.path !== t.path) return;
    setTimeout(() => (reveal.set(null), page?.scrollToLine(to.line)), 50);
  });
  const link = (name: string) => (/^https?:/.test(name) ? void openUrl(name) : followLink(name));
  return (
    <View class="flex-1 min-h-0">
      {t.conflict() ? <Conflict what="document" onTheirs={() => closeGone(t.path) || reloadText(t)} onMine={() => saveText(t, true)} /> : null}
      {table || map ? (
        <View class="h-10 px-3 flex-row items-center gap-2">
          {drawn() ? <ShowMenu path={t.path} /> : null}
          <View class="flex-1" />
          <Button label={map ? "Map" : "Table"} on={map ? drawn() : cells()} onPress={() => (map ? showMap(t.path) : cells.set(true))} />
          <Button label="Text" on={map ? !drawn() : !cells()} onPress={asText} />
        </View>
      ) : null}
      {map ? <MapMistake path={t.path} /> : null}
      {t.round() >= 0 ? (
        doc ? (
          <Words path={t.path}>{(onMenu) => <MarkdownEditor label="Document text" scale={setting<number>("look.text") / USUAL} text={t.given()} onChange={(text) => typed(t, text)} onBlur={() => saveText(t)} onLink={link} onSelect={(all) => markWords(t.path, all)} onMenu={onMenu} marks={marks()} onPlace={(line, column) => showAt(t.path, { line, column })} onEditor={(r, tables) => ((page = r), (t.settle = tables.settle), hold(t.path, r, tables))} onMove={() => void follow()} />}</Words>
        ) : drawn() ? (
          <MapPage path={t.path} />
        ) : cells() ? (
          <Table file={t} />
        ) : (
          <Words path={t.path}>{(onMenu) => <Code file={t} onMenu={onMenu} />}</Words>
        )
      ) : null}
    </View>
  );
}

export const sized = (bytes: number) => (bytes < 1000 ? `${bytes} bytes` : bytes < 1e6 ? `${(bytes / 1000).toFixed(1)} KB` : `${(bytes / 1e6).toFixed(1)} MB`);

export function OtherPage(props: { path: string }) {
  const info = infoOf(props.path);
  return (
    <View class="flex-1 items-center justify-center gap-2">
      <Icon name={kindOf(props.path)} size={44} />
      <Text class="mt-2 text-lg font-semibold text-foreground">{nameOf(props.path)}</Text>
      <Text class="mb-3 text-sm text-muted-foreground">{info ? sized(info.bytes) : ""}</Text>
      <View class="flex-row gap-2">
        <Button label="Open in another app" onPress={() => openOutside(props.path)} />
        {kindOf(props.path) === "other" ? <Button label="Open as text" onPress={() => openAsText(props.path)} /> : null}
      </View>
    </View>
  );
}
