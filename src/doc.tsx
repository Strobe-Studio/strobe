// The document editor: formatted to read, or its text to write.
import { openUrl, Scroll, Text, untracked, View } from "nsh";
import { Editor, Input, TextView } from "nsh/base";
import { closeDoc, doc, docConflict, docSaved, followLink, reloadDoc, saveDoc, setFormatted, typed } from "./studio";
import { Button, Conflict } from "./ui";

/** Our callouts and [[links]], written the way TextView reads them. */
const readable = (source: string) =>
  source
    .replace(/\[!must\]\n> ?/g, "[!IMPORTANT]\n> **Must:** ")
    .replace(/\[!avoid\]\n> ?/g, "[!CAUTION]\n> **Avoid:** ")
    .replace(/\[\[([^\]|\n]+)(?:\|([^\]\n]+))?\]\]/g, (_, to: string, name?: string) => `[${name ?? to}](doc:${encodeURIComponent(to)})`);

const languageOf = (path: string) => path.split(".").pop() ?? "";

export function Doc() {
  return (
    <View class="flex-1 min-w-0 bg-background">
      <View class="h-11 px-3 flex-row items-center gap-1 border-b border-border">
        <Text class="flex-1 min-w-0 text-sm font-semibold text-foreground">{`${doc()?.path.split("/").pop() ?? ""}${docSaved() ? "" : "  (saving)"}`}</Text>
        {doc()?.path.endsWith(".md") ? (
          <View class="flex-row gap-1">
            <Button label="Read" on={!!doc()?.formatted} onPress={() => setFormatted(true)} />
            <Button label="Write" on={!doc()?.formatted} onPress={() => setFormatted(false)} />
          </View>
        ) : null}
        <Button label="Close" hint="Close document" onPress={closeDoc} />
      </View>
      {docConflict() ? <Conflict what="document" onTheirs={reloadDoc} onMine={() => saveDoc(true)} /> : null}
      {(() => {
        // A new editor for each document, so undo never brings back another one's text.
        const d = doc();
        if (!d) return null;
        return d.formatted ? (
          <Scroll class="flex-1" contentClass="px-6 py-5">
            <TextView
              markdown={readable(d.text)}
              selectable
              class="text-foreground"
              onLinkPress={({ url }) => (url.startsWith("doc:") ? followLink(decodeURIComponent(url.slice(4))) : /^https?:/.test(url) ? void openUrl(url) : undefined)}
            />
          </Scroll>
        ) : (
          d.path.endsWith(".md") ? (
            // Not nsh's Editor: on Linux (0.11) it hides the last word of a full wrapped row.
            <Input
              multiline
              autoCorrect={false}
              class="flex-1 px-6 py-5 font-mono text-sm leading-6 text-foreground"
              accessibilityLabel="Document text"
              defaultValue={untracked(() => d.text)}
              onChange={({ value }) => typed(value)}
              onBlur={() => saveDoc()}
            />
          ) : (
            <Editor
              class="flex-1"
              accessibilityLabel="Document text"
              defaultValue={untracked(() => d.text)}
              language={languageOf(d.path)}
              fontSize={14}
              lineHeight={22}
              onChange={({ value }) => typed(value)}
              onBlur={() => saveDoc()}
            />
          )
        );
      })()}
    </View>
  );
}
