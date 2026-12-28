// What a file looks like in a pane: a document, code, a picture, or a card for the rest.
import { effect, Image, openUrl, signal, Text, untracked, View } from "nsh";
import { Editor, type EditorRef } from "nsh/base";
import { openOutside } from "./files";
import { Icon } from "./icons";
import { MarkdownEditor } from "./markdown";
import { setting } from "./settings";
import { infoOf, type OpenText, reloadText, saveText, textOf, typed } from "./studio";
import { closeGone, followLink, goal, kindOf, nameOf, openAsText } from "./tabs";
import { Button, Conflict } from "./ui";

/** Where the cursor is in a code file. */
export const caret = signal<{ path: string; line: number; column: number } | null>(null);
/** How large the pictures shown so far are. */
export const pictureSize = signal<Record<string, string>>({});

/** The size of the text that everything here was made for. */
const USUAL = 14;

function Code(props: { file: OpenText }) {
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
      ref={(r: EditorRef) => (editor = r)}
      class="flex-1"
      accessibilityLabel="File text"
      defaultValue={untracked(() => t.text())}
      language={nameOf(t.path)}
      fontSize={setting<number>("look.text")}
      lineHeight={Math.round((setting<number>("look.text") * 22) / USUAL)}
      onChange={({ value }) => typed(t, value)}
      onSelectionChange={({ selections }) => selections[0] && caret.set({ path: t.path, line: selections[0].head.line + 1, column: selections[0].head.column + 1 })}
      onBlur={() => saveText(t)}
    />
  );
}

/** A file made of text. It keeps its undo steps while its tab is open. */
export function TextPage(props: { path: string }) {
  const t = textOf(props.path)!;
  // Asked once: a new list of files must not build the editor again, which would bring back older text.
  const doc = untracked(() => kindOf(t.path) === "doc");
  // A tab that moved to the other side starts from what was typed, not from the file.
  t.given.set(untracked(() => t.text()));
  const link = (name: string) => (/^https?:/.test(name) ? void openUrl(name) : followLink(name));
  return (
    <View class="flex-1 min-h-0">
      {t.conflict() ? <Conflict what="document" onTheirs={() => closeGone(t.path) || reloadText(t)} onMine={() => saveText(t, true)} /> : null}
      {t.round() >= 0 ? (
        doc ? (
          <MarkdownEditor label="Document text" scale={setting<number>("look.text") / USUAL} text={t.given()} onChange={(text) => typed(t, text)} onBlur={() => saveText(t)} onLink={link} />
        ) : (
          <Code file={t} />
        )
      ) : null}
    </View>
  );
}

/** On a middle grey, so black and white drawings without a background both show. */
export function PicturePage(props: { path: string }) {
  const note = signal("");
  const full = infoOf(props.path)?.full;
  return (
    <View class="flex-1 min-h-0 p-6 gap-3" style={{ backgroundColor: "#5f616a" }}>
      <Image
        class="flex-1 min-h-0 w-full"
        style={{ objectFit: "scale-down" }}
        accessibilityLabel={nameOf(props.path)}
        src={full ? `file://${full.split("/").map(encodeURIComponent).join("/")}` : undefined}
        onLoad={({ size }) => pictureSize.update((all) => ({ ...all, [props.path]: `${size.width} × ${size.height}` }))}
        onError={() => note.set("This picture could not be shown.")}
      />
      {note() ? <Text class="text-sm text-center text-muted-foreground">{note()}</Text> : null}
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
