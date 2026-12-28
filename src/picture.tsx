// A picture in a pane: as large as fits, and closer or further by hand. Also what the View menu does with it.
import { computed, Image, signal, Text, View, type WheelEvent } from "nsh";
import { keyOf } from "./commands";
import { infoOf } from "./studio";
import { inFront, kindOf, nameOf } from "./tabs";
import { IconButton, RING } from "./ui";

type Size = { width: number; height: number };
/** How a picture is looked at: how large, or null for as large as fits, and which of its points is in the middle, from 0 to 1. */
type Look = { scale: number | null; x: number; y: number };
const FITTED: Look = { scale: null, x: 0.5, y: 0.5 };
/** Free around a fitted picture. */
const MARGIN = 24;
const STEPS = [0.05, 0.1, 0.25, 0.5, 1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64];

/** How large the pictures shown so far are. */
const sizes = signal<Record<string, Size>>({});
/** How they are looked at. Kept for as long as the window is open. */
const looks = signal<Record<string, Look>>({});
/** The room each one has. */
const rooms = signal<Record<string, Size>>({});

export const pictureSize = (path: string) => (sizes()[path] ? `${sizes()[path].width} × ${sizes()[path].height}` : "");
const isVector = (path: string) => /\.svg$/i.test(path);

/** The largest that fits. A small picture grows in whole steps, so that its pixels stay equal squares. */
export function fitting(size: Size, room: Size, vector: boolean): number {
  const most = Math.min((room.width - MARGIN * 2) / size.width, (room.height - MARGIN * 2) / size.height);
  const scale = most > 1 && !vector ? Math.floor(most) : most;
  return Math.min(64, Math.max(0.01, scale));
}

const lookOf = (path: string) => looks()[path] ?? FITTED;
function scaleOf(path: string): number {
  const [size, room] = [sizes()[path], rooms()[path]];
  return lookOf(path).scale ?? (size && room ? fitting(size, room, isVector(path)) : 1);
}

/** Along one side: what is smaller than the room is in its middle, and what is larger leaves no gap. */
const held = (at: number, long: number, room: number) => (long <= room ? 0.5 : Math.min(1 - room / 2 / long, Math.max(room / 2 / long, at)));
function set(path: string, scale: number | null, x: number, y: number) {
  const [size, room] = [sizes()[path], rooms()[path]];
  if (!size || !room) return;
  const by = scale ?? fitting(size, room, isVector(path));
  looks.update((all) => ({ ...all, [path]: { scale, x: held(x, size.width * by, room.width), y: held(y, size.height * by, room.height) } }));
}

/** Another size, while the point at this distance from the middle of the room stays where it is. */
function zoom(path: string, scale: number, dx = 0, dy = 0) {
  const [size, look, was] = [sizes()[path], lookOf(path), scaleOf(path)];
  if (!size) return;
  const to = Math.min(64, Math.max(0.05, scale));
  set(path, to, look.x + (dx / was - dx / to) / size.width, look.y + (dy / was - dy / to) / size.height);
}
function move(path: string, dx: number, dy: number) {
  const [size, look, scale] = [sizes()[path], lookOf(path), scaleOf(path)];
  if (size) set(path, look.scale, look.x - dx / scale / size.width, look.y - dy / scale / size.height);
}
/** The next size of the list, closer or further. */
function step(path: string, closer: boolean, dx = 0, dy = 0) {
  const now = scaleOf(path);
  const next = closer ? STEPS.find((s) => s > now * 1.001) : STEPS.findLast((s) => s < now * 0.999);
  if (next) zoom(path, next, dx, dy);
}

const front = () => (inFront() && kindOf(inFront()!) === "image" ? inFront()! : null);
export const noPicture = () => !front();
export const closer = () => front() && step(front()!, true);
export const further = () => front() && step(front()!, false);
export const fit = () => front() && set(front()!, null, 0.5, 0.5);
export const actual = () => front() && zoom(front()!, 1);

/** On a middle grey, so black and white drawings without a background both show. */
export function PicturePage(props: { path: string }) {
  const note = signal("");
  const full = computed(() => infoOf(props.path)?.full);
  const scale = computed(() => scaleOf(props.path));
  const place = computed(() => {
    const [size, room, look] = [sizes()[props.path], rooms()[props.path], lookOf(props.path)];
    // Until its size is known it is laid out as it is, which is what tells the size.
    if (!size || !room) return { left: 0, top: 0, opacity: 0 };
    const [width, height] = [size.width * scale(), size.height * scale()];
    const at = (part: number, long: number, wide: number) => Math.round(wide / 2 - held(part, long, wide) * long);
    return { left: at(look.x, width, room.width), top: at(look.y, height, room.height), width, height, opacity: 1 };
  });
  const larger = computed(() => {
    const [size, room] = [sizes()[props.path], rooms()[props.path]];
    return !!size && !!room && (size.width * scale() > room.width || size.height * scale() > room.height);
  });
  const fromMiddle = (p: { x: number; y: number }) => {
    const room = rooms()[props.path] ?? { width: 0, height: 0 };
    return [p.x - room.width / 2, p.y - room.height / 2] as const;
  };
  const wheel = (e: WheelEvent) => {
    const notch = e.deltaMode === "lines";
    if (!e.modifiers.control && !e.modifiers.platform) {
      const by = notch ? 40 : 1;
      return e.modifiers.shift && !e.delta.x ? move(props.path, -e.delta.y * by, 0) : move(props.path, -e.delta.x * by, -e.delta.y * by);
    }
    if (!e.delta.y) return;
    if (notch) step(props.path, e.delta.y < 0, ...fromMiddle(e.position));
    else zoom(props.path, scale() * Math.exp(-e.delta.y / 200), ...fromMiddle(e.position));
  };
  let last: { x: number; y: number } | null = null;
  return (
    <View class="flex-1 min-h-0" style={{ backgroundColor: "#5f616a" }}>
      <View
        testID="picture"
        class="flex-1 min-h-0 overflow-hidden"
        style={{ cursor: larger() ? "grab" : "default" }}
        onLayout={({ bounds }) => rooms.update((all) => ({ ...all, [props.path]: { width: bounds.size.width, height: bounds.size.height } }))}
        onWheel={wheel}
        onPinch={(e) => zoom(props.path, scale() * (1 + e.delta), ...fromMiddle(e.position))}
        onTouchStart={(e) => (last = { x: e.pageX, y: e.pageY })}
        onTouchMove={(e) => {
          if (last) move(props.path, e.pageX - last.x, e.pageY - last.y);
          last = { x: e.pageX, y: e.pageY };
        }}
        onTouchEnd={() => (last = null)}
      >
        <Image
          class="absolute"
          style={{ ...place(), objectFit: "fill", imageRendering: scale() > 1 && !isVector(props.path) ? "pixelated" : "auto" }}
          accessibilityLabel={nameOf(props.path)}
          src={full() ? `file://${full()!.split("/").map(encodeURIComponent).join("/")}` : undefined}
          onLoad={({ size }) => (note.set(""), sizes.update((all) => ({ ...all, [props.path]: { width: size.width, height: size.height } })))}
          onError={() => note.set("This picture could not be shown.")}
        />
      </View>
      {note() ? <Text class="absolute left-0 right-0 bottom-14 text-sm text-center text-foreground">{note()}</Text> : null}
      <View class="absolute right-3 bottom-3 h-8 px-1 flex-row items-center rounded-lg border border-border bg-popover">
        <IconButton small icon="minus" label="Further" keys={keyOf("further")} side="top" onPress={() => step(props.path, false)} />
        <View
          role="button"
          accessibilityLabel="Fit the picture"
          accessibilityValue={{ text: `${Math.round(scale() * 100)}%` }}
          onPress={() => set(props.path, null, 0.5, 0.5)}
          class={`h-6 min-w-14 px-1.5 items-center justify-center rounded-md hover:bg-muted ${RING}`}
        >
          <Text class="text-xs text-foreground">{`${Math.round(scale() * 100)}%`}</Text>
        </View>
        <IconButton small icon="plus" label="Closer" keys={keyOf("closer")} side="top" onPress={() => step(props.path, true)} />
      </View>
    </View>
  );
}
