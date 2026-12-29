// The middle of the window: one page, or two side by side.
import { computed, keymap, signal, Text, View } from "nsh";
import { keyOf } from "./commands";
import { NotesAtTheTop, NotesPage } from "./notes.tsx";
import { OtherPage, TextPage } from "./pages";
import { PicturePage } from "./picture";
import { PlayPage } from "./play";
import { Preferences } from "./preferences";
import { ScenePage } from "./stage";
import { isDrawing, type Kind, textOf } from "./studio";
import { focused, focusMode, isFile, isText, kindOf, move, moveToSide, panes, ratio, remember, split, use } from "./tabs";
import { tabIn } from "./top";
import { Handle } from "./ui";

/** Pages that stay as they are when the list of files changes. */
const stays = (kind: Kind) => isDrawing(kind) || kind === "play" || kind === "preferences" || kind === "notes";
/** The side of a page a dragged tab is over. */
const side = (x: number, width: number) => (x < width * 0.3 ? "left" : x > width * 0.7 ? "right" : null);

function Page(props: { pane: number }) {
  const pane = () => panes()[props.pane];
  const on = computed(() => pane()?.on ?? null);
  /** Texts stay built while their tab is open, so nothing typed, undone or scrolled is lost. */
  const texts = computed(() => (pane()?.tabs ?? []).filter((t) => isText(t) && textOf(t)), { equals: (a, b) => a.join("\n") === b.join("\n") });
  /** The file in front, whose notes may stand at the top. */
  const noted = computed(() => (on() && isFile(on()!) ? [on()!] : []), { equals: (a, b) => a[0] === b[0] });
  const other = computed(() => (on() && !texts().includes(on()!) ? on() : null));
  // A new list of files builds a picture or a card again, for it may have changed, but never the stage or the game.
  const shown = computed(() => (other() ? { path: other()!, kind: kindOf(other()!) } : null), { equals: (a, b) => a === b || (!!a && !!b && stays(a.kind) && stays(b.kind) && a.path === b.path) });
  const over = signal<"left" | "right" | "all" | null>(null);
  return (
    <View
      class="flex-1 min-h-0 bg-background"
      onTouchStartCapture={() => use(props.pane)}
      canDrop={(v) => !!tabIn(v)}
      onDragOver={({ x, width }) => over.set(split() ? "all" : side(x, width))}
      onDragLeave={() => over.set(null)}
      onDrop={({ value, x, width }) => {
        over.set(null);
        const to = side(x, width);
        if (split()) move(tabIn(value)!, props.pane);
        else if (to) moveToSide(tabIn(value)!, to);
      }}
    >
      <Each of={noted()}>{(path) => <NotesAtTheTop path={path()} />}</Each>
      <Each of={texts()}>
        {(t) => <View class="flex-1 min-h-0" classList={{ hidden: on() !== t() }}><TextPage path={t()} /></View>}
      </Each>
      {shown() ? (isDrawing(shown()!.kind) ? <ScenePage path={shown()!.path} /> : shown()!.kind === "play" ? <PlayPage /> : shown()!.kind === "preferences" ? <Preferences /> : shown()!.kind === "notes" ? <NotesPage /> : shown()!.kind === "image" ? <PicturePage path={shown()!.path} /> : <OtherPage path={shown()!.path} />) : null}
      {on() ? null : (
        <View class="flex-1 items-center justify-center gap-1.5">
          <Text class="text-sm text-muted-foreground">Nothing is open here.</Text>
          <Text class="text-sm text-muted-foreground">{`${keyOf("find") ? `Press ${keymap.label(keyOf("find")!)}` : "Use the menu"} to find a file, or choose one in the panel.`}</Text>
        </View>
      )}
      {over() ? <View class="absolute top-0 bottom-0 bg-primary/15" style={{ pointerEvents: "none", left: over() === "right" ? "50%" : 0, right: over() === "left" ? "50%" : 0 }} /> : null}
    </View>
  );
}

export function Panes() {
  let width = 1;
  /** In focus mode only the pane in use shows. */
  const shows = (i: number) => !focusMode() || focused() === i;
  return (
    <View class="flex-1 min-w-0 flex-row bg-sidebar" onLayout={({ bounds }) => (width = bounds.size.width)}>
      <Each of={panes().map((_, i) => i)}>
        {(i) => (
          <View
            class="min-w-0"
            classList={{ hidden: !shows(i()), "border-l border-sidebar": i() === 1 }}
            style={{ flexGrow: split() && !focusMode() ? (i() ? 1 - ratio() : ratio()) : 1, flexShrink: 1, flexBasis: 0 }}
          >
            <Page pane={i()} />
          </View>
        )}
      </Each>
      {split() && !focusMode() ? (
        <Handle
          label="Resize the two sides"
          class="top-0 bottom-0 w-2 -ml-1"
          style={{ left: `${ratio() * 100}%` }}
          onMove={(by) => {
            ratio.update((r) => Math.min(0.8, Math.max(0.2, r + by / width)));
            remember();
          }}
        />
      ) : null}
    </View>
  );
}
