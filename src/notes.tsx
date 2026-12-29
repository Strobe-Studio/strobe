// The notes as one sees them: the box, the line at the top of a page, the marks on the stage and the timeline, and the list.
import { cleanup, computed, effect, type InputRef, type JSX, keymap, Scroll, signal, Text, untracked, View, type ViewRef } from "nsh";
import { Input } from "nsh/base";
import { HandOver } from "./hand-over";
import { Icon } from "./icons";
import { atTheTop, beside, box, closeBox, draft, finish, follow, goToNote, holdingC, isGoneNote, keepDraft, noteIn, noteOnArea, pages, placeOf, saveBox, showFrame, showNotes, standBeside, standingOn, turn, views } from "./notes.ts";
import { type Note, notes, playing, project, revision, scene, stageFit } from "./studio";
import { nameOf } from "./tabs";
import { Button, IconButton, RING } from "./ui";

/** The yellow of all marks. */
const YELLOW = "#ffcf3f";
const WIDE = 320;

/** "10:02" for today, and with its day before. */
function when(at: string) {
  const t = new Date(at);
  if (Number.isNaN(t.getTime())) return at;
  const two = (n: number) => String(n).padStart(2, "0");
  const time = `${two(t.getHours())}:${two(t.getMinutes())}`;
  return t.toDateString() === new Date().toDateString() ? time : `${t.getFullYear()}-${two(t.getMonth() + 1)}-${two(t.getDate())} ${time}`;
}
const whoOf = (who: string) => (who === "you" ? "You" : who === "agent" ? "Agent" : who);

function Said(props: { note: Note }) {
  return (
    <View class="gap-2.5">
      {props.note.says.map((s) => (
        <View class="gap-0.5">
          <View class="flex-row items-baseline gap-2">
            <Text class="text-xs font-semibold" classList={{ "text-primary": s.who !== "you", "text-foreground": s.who === "you" }}>{whoOf(s.who)}</Text>
            <Text class="text-xs text-muted-foreground">{when(s.at)}</Text>
          </View>
          <View selectable><Text class="text-sm text-foreground">{s.text}</Text></View>
        </View>
      ))}
    </View>
  );
}

function Box(props: { room: () => { width: number; height: number } }) {
  let field: InputRef | undefined;
  const size = signal({ width: WIDE, height: 190 });
  const at = computed(() => standBeside(beside(), size(), props.room()));
  const note = computed(() => (box() ? noteIn(box()!) : null));
  /** The field starts anew with each note and each place. */
  const which = computed(() => (box() ? `${box()!.path} ${box()!.ids[box()!.at] ?? JSON.stringify(box()!.fresh)}` : ""));
  const text = signal("");
  effect(() => {
    which();
    setTimeout(() => text.set(untracked(draft)));
  });
  effect(() => {
    which();
    // Not while C is held, which would write itself. And later than the menu that this came from, which gives the keys back.
    if (!holdingC()) setTimeout(() => field?.focus(), 120);
  });
  // A multiline field keeps Escape to itself.
  cleanup(keymap.bind("escape", closeBox, { when: "always", forFocus: true, overFocused: true }));
  const many = computed(() => (box()?.ids.length ?? 0) > 1);
  const there = computed(() => !!note());
  const save = () => saveBox(text());
  return (
    <View
      testID="note-box"
      accessibilityLabel="Note"
      class="absolute z-20 p-3 gap-2.5 rounded-lg border border-border bg-popover shadow-xl"
      style={{ left: at().x, top: at().y, width: WIDE }}
      onLayout={({ bounds }) => Math.abs(bounds.size.height - untracked(size).height) > 0.5 && size.set({ width: WIDE, height: bounds.size.height })}
    >
      <View class="flex-row items-center gap-1">
        <Text class="flex-1 min-w-0 text-xs text-muted-foreground truncate">{box() ? placeOf(box()!) : ""}</Text>
        {many() ? (
          <View class="flex-row items-center">
            <Text class="text-xs text-muted-foreground">{`${box()!.at + 1} of ${box()!.ids.length}`}</Text>
            <IconButton small icon="back1" label="The note before" side="top" onPress={() => turn(-1)} />
            <IconButton small icon="on1" label="The next note" side="top" onPress={() => turn(1)} />
          </View>
        ) : null}
        <IconButton small icon="close" label="Close the note" side="top" onPress={closeBox} />
      </View>
      {note() ? <Scroll style={{ maxHeight: 220 }}><Said note={note()!} /></Scroll> : null}
      <Input
        ref={(r: InputRef) => (field = r)}
        multiline
        class="min-h-[60px] max-h-[140px] px-2 py-1.5 rounded-md bg-input text-sm text-foreground"
        accessibilityLabel={there() ? "Say more" : "What should be different"}
        placeholder={there() ? "Say more, and it is open again" : "What should be different?"}
        value={text()}
        onChange={({ value }) => (text.set(value), keepDraft(value))}
      />
      <View class="flex-row items-center gap-2">
        <Button label="Save" main off={!text().trim()} onPress={save} />
        <View class="flex-1" />
        {there() ? <Button label="Done" hint="Set this note to done" onPress={finish} /> : null}
      </View>
    </View>
  );
}

/** Over the whole window, so that the box can stand anywhere beside its place. */
export function NoteBox() {
  const room = signal({ width: 1500, height: 920 });
  const on = computed(() => !!box());
  return (
    <View
      class="absolute left-0 right-0 top-0 bottom-0"
      style={{ pointerEvents: "box-none" }}
      onLayout={({ bounds }) => {
        room.set(bounds.size);
        // What it is about has its new place a moment later.
        setTimeout(() => void follow(), 50);
      }}
    >
      {on() ? <Box room={room} /> : null}
    </View>
  );
}

const count = (n: number) => `${n} ${n === 1 ? "note" : "notes"}`;
const rectOf = async (view?: ViewRef) => {
  const m = await view?.measure();
  return m ? { x: m.pagePosition.x, y: m.pagePosition.y, width: m.bounds.size.width, height: m.bounds.size.height } : null;
};

/** At the top of a page: the notes on the whole file, and those whose place is gone. */
export function NotesAtTheTop(props: { path: string }) {
  let top: ViewRef | undefined;
  const path = untracked(() => props.path);
  const where = async () => {
    const at = await rectOf(top);
    // The whole page under it.
    return at && { ...at, height: 10000 };
  };
  pages.set(path, where);
  cleanup(() => void (pages.get(path) === where && pages.delete(path)));
  const all = computed(() => atTheTop(props.path), { equals: (a, b) => a.length === b.length && a.every((n, i) => n === b[i]) });
  const some = computed(() => all().length > 0);
  const says = () => {
    const gone = all().filter(isGoneNote);
    const text = all()[0]?.on?.text?.replace(/\s+/g, " ").trim();
    if (all().length === 1) return !gone.length ? "A note on this file" : text ? `The words of a note are gone: "${text}"` : "The place of a note is gone";
    return gone.length ? `${count(all().length)} here, ${gone.length === all().length ? "and their places are" : gone.length === 1 ? "and the place of one is" : `and the places of ${gone.length} are`} gone` : `${count(all().length)} on this file`;
  };
  // A view of its own, because what a part gives back is asked only once.
  return (
    <View ref={(r: ViewRef) => (top = r)}>
      {some() ? (
        <View class="px-3 py-1.5 flex-row">
          <View
            role="button"
            testID="notes-at-the-top"
            accessibilityLabel={says()}
            onPress={() => showNotes(props.path, all().map((n) => n.id), where)}
            class={`min-w-0 shrink h-7 px-2.5 flex-row items-center gap-2 rounded-md bg-muted hover:bg-accent ${RING}`}
          >
            <Icon name="note" size={14} class="tint-primary" />
            <Text class="min-w-0 shrink text-sm text-foreground truncate">{says()}</Text>
          </View>
        </View>
      ) : null}
    </View>
  );
}

// ---- the stage ----

type Four = [number, number, number, number];
/** The area that is being drawn with C held, in points of the stage. */
const drawing = signal<{ x: number; y: number; toX: number; toY: number } | null>(null);
export const isDrawingArea = () => !!untracked(drawing);
export const beginArea = (at: { x: number; y: number }) => drawing.set({ x: at.x, y: at.y, toX: at.x, toY: at.y });
export const stretchArea = (at: { x: number; y: number }) => drawing.update((d) => d && { ...d, toX: at.x, toY: at.y });
/** Opens the box for what was drawn. Less than a few points is no area. */
export function endArea(size: { width: number; height: number }) {
  const [d, s] = [untracked(drawing), untracked(scene)];
  drawing.set(null);
  const fit = stageFit(size.width, size.height);
  if (!d || !s || !fit || Math.abs(d.toX - d.x) < 6 || Math.abs(d.toY - d.y) < 6) return;
  const [ox, oy, k] = fit;
  const [x, y] = [Math.round((Math.min(d.x, d.toX) - ox) / k), Math.round((Math.min(d.y, d.toY) - oy) / k)];
  noteOnArea(s.path, s.frame, [x, y, Math.max(1, Math.round(Math.abs(d.toX - d.x) / k)), Math.max(1, Math.round(Math.abs(d.toY - d.y) / k))]);
}

/** The outlines of the areas on the frame in view. They are views over the stage, so no render has them. */
export function Areas(props: { size: () => { width: number; height: number } }) {
  let around: ViewRef | undefined;
  const fit = computed((): number[] => (revision(), scene() ? (stageFit(props.size().width, props.size().height) ?? [0, 0, 1]) : [0, 0, 1]), { equals: (a, b) => a.join() === b.join() });
  const place = ([x, y, w, h]: number[]) => ({ left: fit()[0] + x * fit()[2], top: fit()[1] + y * fit()[2], width: w * fit()[2], height: h * fit()[2] });
  views.area = async (area) => {
    const from = await rectOf(around);
    const { left, top, width, height } = place(area);
    return from && { x: from.x + left, y: from.y + top, width, height };
  };
  const shown = computed(() => (playing() || !scene() ? [] : standingOn(scene()!.path).filter((n) => n.on?.area && n.on.frame === scene()!.frame)), { equals: (a, b) => a.length === b.length && a.every((n, i) => n === b[i]) });
  /** The one that is being written about has its outline already. */
  const fresh = computed(() => {
    const f = box()?.fresh;
    return f && "area" in f && f.frame === scene()?.frame ? f.area : null;
  });
  const now = () => drawing()!;
  const going = computed(() => !!drawing());
  /** All at the place of the press: areas may lie over each other. */
  const show = (n: Note) => {
    const [x, y, w, h] = n.on!.area as Four;
    const touches = ([a, b, c, d]: Four) => a < x + w && x < a + c && b < y + h && y < b + d;
    showFrame(n.path, [n, ...shown().filter((o) => o !== n && touches(o.on!.area as Four))]);
  };
  const EDGE = 10;
  return (
    <View ref={(r: ViewRef) => (around = r)} class="absolute left-0 right-0 top-0 bottom-0" style={{ pointerEvents: "box-none" }}>
      {shown().map((n) => (
        <View testID="note-area" class="absolute" style={{ ...place(n.on!.area!), pointerEvents: "box-none" }}>
          <View class="absolute left-0 right-0 top-0 bottom-0 border" style={{ borderColor: YELLOW, pointerEvents: "none" }} />
          {/* Only the edge takes a press: what is inside can still be drawn on. */}
          {([{ left: 0, right: 0, top: -EDGE / 2, height: EDGE }, { left: 0, right: 0, bottom: -EDGE / 2, height: EDGE }, { top: 0, bottom: 0, left: -EDGE / 2, width: EDGE }, { top: 0, bottom: 0, right: -EDGE / 2, width: EDGE }]).map((edge, i) => (
            <View class="absolute" style={{ ...edge, cursor: "pointer" }} role={i ? undefined : "button"} accessibilityLabel={i ? undefined : "Note on an area"} onTouchStart={(e) => e.stopPropagation()} onPress={() => show(n)} />
          ))}
        </View>
      ))}
      {fresh() ? <View class="absolute border border-dashed" style={{ ...place(fresh()!), borderColor: YELLOW, pointerEvents: "none" }} /> : null}
      {going() ? <View testID="drawing-area" class="absolute border border-dashed" style={{ borderColor: YELLOW, pointerEvents: "none", left: Math.min(now().x, now().toX), top: Math.min(now().y, now().toY), width: Math.abs(now().toX - now().x), height: Math.abs(now().toY - now().y) }} /> : null}
    </View>
  );
}

// ---- the timeline ----

/** The marks in the ruler, over the frames that notes are on. */
export function FrameMarks(props: { cell: number; first: number; last: number }): JSX.Element {
  const all = computed(() => {
    const byFrame = new Map<number, Note[]>();
    if (scene()) for (const n of standingOn(scene()!.path)) if (n.on?.frame !== undefined && !n.on.area && !n.gone) byFrame.set(n.on.frame, [...(byFrame.get(n.on.frame) ?? []), n]);
    return [...byFrame].filter(([frame, here]) => Math.max(...here.map((n) => n.on!.to ?? frame)) >= props.first && frame <= props.last).map(([frame, here]) => ({ frame, here, to: Math.max(...here.map((n) => n.on!.to ?? frame)) }));
  }, { equals: (a, b) => a.length === b.length && a.every((m, i) => m.to === b[i].to && m.here.length === b[i].here.length && m.here.every((n, k) => n === b[i].here[k])) });
  return (
    <View class="absolute left-0 right-0 top-0 bottom-0" style={{ pointerEvents: "box-none" }}>
      {all().map(({ frame, here, to }) => (
        <View class="absolute" style={{ left: (frame - 1) * props.cell, top: 0, bottom: 0, width: (to - frame + 1) * props.cell, pointerEvents: "box-none" }}>
          {to > frame ? <View class="absolute left-0 right-0 h-0.5" style={{ bottom: 0, backgroundColor: YELLOW, pointerEvents: "none" }} /> : null}
          <View
            role="button"
            testID="note-frame"
            accessibilityLabel={here.length > 1 ? `${here.length} notes on frame ${frame}` : `Note on frame ${frame}`}
            class={`absolute left-0 items-center justify-end ${RING}`}
            style={{ top: 0, bottom: 0, width: props.cell, cursor: "pointer" }}
            onTouchStart={(e) => e.stopPropagation()}
            onPress={() => showFrame(here[0].path, here)}
          >
            <Icon name="mark" size={10} class="tint-primary" />
          </View>
        </View>
      ))}
    </View>
  );
}

// ---- the list ----

const STATES = [["open", "Open"], ["answered", "Answered"], ["done", "Done"]] as const;
const which = signal<Note["state"]>("open");
/** What to say to any agent. */
const wish = () => `In ${project()?.root ?? ""}, do my open notes. \`strobe notes\` lists them.`;

function Row(props: { note: Note }) {
  const n = () => props.note;
  const last = () => n().says.at(-1)!;
  const place = () => n().place.slice(n().path.length).replace(/^[:,]\s*/, "").replace(/^./, (c) => c.toUpperCase()) || "The whole file";
  return (
    <View role="button" testID="note-row" accessibilityLabel={`Note: ${n().says[0].text}`} onPress={() => goToNote(n())} class={`px-3 py-2 gap-1 rounded-md hover:bg-muted ${RING}`}>
      <Text class="text-xs text-muted-foreground truncate">{place()}</Text>
      <Text class="text-sm text-foreground">{n().says[0].text}</Text>
      {n().says.length > 1 ? (
        <View class="flex-row gap-2">
          <Text class="shrink-0 text-sm font-semibold" classList={{ "text-primary": last().who !== "you", "text-foreground": last().who === "you" }}>{whoOf(last().who)}</Text>
          <Text class="flex-1 min-w-0 text-sm text-muted-foreground">{last().text}</Text>
        </View>
      ) : null}
    </View>
  );
}

/** The tab with all notes of the project, by file. */
export function NotesPage() {
  const all = computed(() => notes().filter((n) => n.state === which()));
  const files = computed(() => [...new Set(all().map((n) => n.path))].sort());
  const someOpen = computed(() => notes().some((n) => n.state === "open"));
  const text = computed(wish);
  return (
    <Scroll class="flex-1">
      <View testID="notes" class="self-center w-full max-w-[720px] p-6 gap-5">
        {someOpen() ? <HandOver text={text()} /> : null}
        <View class="flex-row gap-1.5">
          {STATES.map(([state, label]) => {
            const n = () => notes().filter((x) => x.state === state).length;
            return <Button label={n() ? `${label} (${n()})` : label} hint={`${label} notes`} on={which() === state} onPress={() => which.set(state)} />;
          })}
        </View>
        {files().map((path) => (
          <View class="gap-0.5">
            <View class="px-3 pb-1 flex-row items-baseline gap-2">
              <Text class="shrink-0 text-sm font-semibold text-foreground">{nameOf(path)}</Text>
              <Text class="min-w-0 text-xs text-muted-foreground truncate">{path}</Text>
            </View>
            {all().filter((n) => n.path === path).map((n) => <Row note={n} />)}
          </View>
        ))}
        {files().length ? null : <Text class="px-3 text-sm text-muted-foreground">{which() === "open" ? "No open notes. Select words or frames, or hold C and drag on the stage, and write what should be different." : which() === "answered" ? "No answered notes." : "No notes are done yet."}</Text>}
      </View>
    </Scroll>
  );
}
