// Layers and frames. A dot is a drawn frame; a line behind it means the app makes the frames in between.
import { computed, effect, type Point, Scroll, signal, Text, untracked, View, type ScrollRef, type ViewRef } from "nsh";
import { Input } from "nsh/base";
import { command, type Command, labelOf, keyOf } from "./commands";
import { CopyMenu } from "./hand-over";
import type { IconName } from "./icons";
import { follow as followBox, views } from "./notes.ts";
import { FrameMarks } from "./notes.tsx";
import { choose, chosenNow } from "./point";
import { type Layer, looping, playFrame, playing, run, scene } from "./studio";
import { focusStage } from "./stage";
import { inFront, open } from "./tabs";
import { Handle, IconButton } from "./ui";

const CELL = 14;
const ROW = 26;
const RULER = 22;
const NAMES = 188;
const height = signal(208);
/** The part of the timeline in view, in points. Only that much is built: an animation can have thousands of frames. */
const view = signal({ left: 0, width: 1500 });
/** The first and last frame to build, in steps, so scrolling a little builds nothing new. */
const near = computed(() => Math.floor(view().left / 700));
const wide = computed(() => Math.ceil(view().width / CELL / 50 + 1) * 50);
const first = () => (near() - 1) * 50 + 1;
const last = () => first() + 100 + wide();
const now = () => (playing() ? playFrame() : (scene()?.frame ?? 1));
const layers = computed(() => [...(scene()?.layers ?? [])].reverse());
const length = computed(() => scene()?.length ?? 1);
const frameAt = (x: number) => Math.min(length(), Math.max(1, Math.floor(x / CELL) + 1));
const seek = (x: number) => run({ do: "set_frame", frame: Math.max(1, Math.floor(x / CELL) + 1) });

/** The frames of a layer that are chosen, the first and the last. */
const stretch = computed(() => {
  const c = chosenNow();
  return c?.is === "frames" ? c : null;
});
/** Where the stretch began, which stays when it gets longer or shorter. */
let began = 1;
/** Goes to a frame of a layer. With more, all from where one was to there are chosen. */
function goTo(layer: string, x: number, more: boolean) {
  const to = frameAt(x);
  if (!more || scene()?.layer !== layer) began = more ? to : 0;
  else if (stretch()?.layer !== layer) began = now();
  run({ do: "set_layer", layer });
  seek(x);
  choose(more ? { is: "frames", layer, from: Math.min(began, to), to: Math.max(began, to) } : null);
}
/** A right press means the frame under it, or the stretch that it is in. */
function mean(layer: string, x: number) {
  const [s, at] = [stretch(), frameAt(x)];
  if (scene() && inFront() !== scene()!.path) open(scene()!.path);
  if (s?.layer === layer && at >= s.from && at <= s.to) return;
  goTo(layer, x, false);
  began = at;
  choose({ is: "frames", layer, from: at, to: at });
}

function LayerName(props: { layer: Layer }) {
  const naming = signal(false);
  const name = signal("");
  const rename = () => {
    if (naming() && name().trim() && name() !== props.layer.name) run({ do: "rename_layer", layer: props.layer.id, name: name() });
    naming.set(false);
  };
  return (
    <View
      class="pl-3 pr-1 flex-row items-center"
      classList={{ "bg-accent": scene()?.layer === props.layer.id, "hover:bg-muted": scene()?.layer !== props.layer.id }}
      style={{ height: ROW }}
      role="button"
      accessibilityLabel={`Layer ${props.layer.name}`}
      onPress={(e) => {
        if (e.clickCount !== 2) return run({ do: "set_layer", layer: props.layer.id });
        name.set(props.layer.name);
        naming.set(true);
      }}
    >
      {naming() ? (
        <Input autoFocus selectTextOnFocus class="h-6 flex-1 min-w-0 px-1 rounded bg-input text-sm text-foreground" accessibilityLabel="Layer name" value={name()} onChange={({ value }) => name.set(value)} onSubmit={rename} onBlur={rename} />
      ) : (
        <Text class="flex-1 min-w-0 text-sm text-foreground truncate">{props.layer.name}</Text>
      )}
      <IconButton small icon={props.layer.hidden ? "hidden" : "eye"} label={`${props.layer.hidden ? "Show" : "Hide"} ${props.layer.name}`} onPress={() => run({ do: "layer_flags", layer: props.layer.id, hidden: !props.layer.hidden })} />
      <IconButton small icon={props.layer.locked ? "lock" : "unlock"} label={`${props.layer.locked ? "Unlock" : "Lock"} ${props.layer.name}`} onPress={() => run({ do: "layer_flags", layer: props.layer.id, locked: !props.layer.locked })} />
    </View>
  );
}

function Track(props: { layer: Layer }) {
  const spans = computed(() =>
    props.layer.keys
      .filter((k) => k.at <= length())
      .map((k, i, all) => ({ ...k, end: Math.min(all[i + 1]?.at ?? length() + 1, length() + 1) }))
      .filter((k) => k.end >= first() && k.at <= last()),
  );
  const long = computed(() => (stretch()?.layer === props.layer.id && stretch()!.to > stretch()!.from ? stretch() : null));
  const menu = signal<Point | null>(null);
  return (
    <View
      style={{ height: ROW }}
      accessibilityLabel={`Frames of ${props.layer.name}`}
      onTouchStart={(e) => goTo(props.layer.id, e.locationX, e.modifiers.shift)}
      onContextMenu={(e) => (mean(props.layer.id, e.position.x), menu.set(e.position))}
    >
      {/* The bars take no presses: a touch says where it is in the view under it, and that has to be the whole layer. */}
      {spans().map((k) => (
        <View
          class="absolute rounded-sm"
          classList={{ "bg-chart-1": !!k.tween, "bg-chart-3": !k.tween && !k.empty, "border border-border": !k.tween && k.empty }}
          style={{ pointerEvents: "none", left: (k.at - 1) * CELL + 1, top: 3, width: Math.max((k.end - k.at) * CELL - 2, 2), height: ROW - 6 }}
        >
          {k.tween && k.end - k.at > 1 ? <View class="absolute h-px bg-chart-2" style={{ left: 15, right: 5, top: 9.5 }} /> : null}
          <View class="absolute rounded-full" classList={{ "bg-foreground": !k.empty, "border border-muted-foreground": k.empty }} style={{ left: 3, top: 7, width: 6, height: 6 }} />
        </View>
      ))}
      {long() ? <View testID="stretch" class="absolute rounded-sm border border-primary bg-primary/25" style={{ pointerEvents: "none", left: (long()!.from - 1) * CELL, top: 1, width: (long()!.to - long()!.from + 1) * CELL, height: ROW - 2 }} /> : null}
      <CopyMenu at={menu()} onClose={() => (menu.set(null), focusStage())} />
    </View>
  );
}

function Ruler() {
  let ruler: ViewRef | undefined;
  views.frames = async (from, to) => {
    const at = (await ruler?.measure())?.pagePosition;
    if (!at) return null;
    // Only what is in view of a long stretch.
    const { left, width } = untracked(view);
    const [a, b] = [Math.max((from - 1) * CELL, left), Math.min(to * CELL, left + width)];
    return { x: at.x + a, y: at.y, width: Math.max(CELL, b - a), height: RULER + untracked(layers).length * ROW };
  };
  const marks = computed(() => Array.from({ length: Math.ceil(length() / 5) }, (_, i) => i * 5 || 1).filter((f) => f >= first() && f <= last()));
  return (
    <View ref={(r: ViewRef) => (ruler = r)} style={{ height: RULER }} accessibilityLabel="Frame ruler" onTouchStart={(e) => seek(e.locationX)} onMouseMove={(e) => e.pressedButton === "left" && seek(e.position.x)}>
      {marks().map((f) => (
        <Text class="absolute text-xs text-muted-foreground" style={{ left: (f - 1) * CELL + 3, top: 3 }}>{String(f)}</Text>
      ))}
      <FrameMarks cell={CELL} first={first()} last={last()} />
    </View>
  );
}

/** Every fifth frame a little lighter, as in Flash. */
function Stripes() {
  const at = computed(() => Array.from({ length: Math.floor(length() / 5) }, (_, i) => (i + 1) * 5).filter((f) => f >= first() && f <= last()));
  return (
    <View class="absolute" style={{ pointerEvents: "none", left: 0, top: RULER, height: layers().length * ROW }}>
      {at().map((f) => <View class="absolute bg-muted/50" style={{ left: (f - 1) * CELL, top: 0, bottom: 0, width: CELL }} />)}
    </View>
  );
}

function Act(props: { id: string; icon: IconName; small?: boolean; on?: boolean }) {
  const c: Command = command(props.id);
  return <IconButton icon={props.icon} label={labelOf(c)} keys={keyOf(c.id)} off={c.off?.()} on={props.on} small={props.small} side="top" onPress={c.run} />;
}

export function Timeline() {
  let scroll: ScrollRef | undefined;
  /** In a narrow pane the frame buttons stay in the Insert menu only. */
  const roomy = computed(() => view().width + NAMES > 460);
  const room = computed(() => view().width);
  // A timeline that was just built stands at its start, wherever the one before it was.
  view.set({ left: 0, width: untracked(view).width });
  const follow = () => {
    const x = (now() - 1) * CELL;
    const { left, width } = view();
    if (x < left || x > left + width - CELL * 2) scroll?.scrollTo({ x: Math.max(0, x - CELL * 4), animated: false });
  };
  // Keeps the current frame in view, also when there is less room.
  effect(() => {
    now();
    room();
    untracked(follow);
  });
  return (
    <View class="bg-background" style={{ height: height() }}>
      <View class="h-10 pl-3 pr-2 flex-row items-center gap-3">
        <View class="flex-1 min-w-0 flex-row items-center gap-2">
          <Text class="shrink-0 text-sm font-semibold text-foreground">{`Frame ${now()} of ${length()}`}</Text>
          <Text class="min-w-0 text-sm text-muted-foreground truncate">{view().width + NAMES > 620 ? `${((now() - 1) / (scene()?.fps ?? 24)).toFixed(2)}s` : ""}</Text>
        </View>
        <View role="toolbar" accessibilityLabel="Playing" class="flex-row items-center gap-0.5">
          <Act small id="first" icon="first" />
          <Act small id="left" icon="back1" />
          <IconButton small icon={playing() ? "stop" : "play"} label={playing() ? "Stop the scene" : "Play the scene"} keys={keyOf("play")} side="top" onPress={command("play").run} />
          <Act small id="right" icon="on1" />
          <Act small id="last" icon="last" />
          <Act small id="loop" icon="loop" on={looping()} />
        </View>
        <View class="flex-1 min-w-0 flex-row justify-end items-center gap-0.5" classList={{ hidden: !roomy() }}>
          <Act small id="key" icon="key" />
          <Act small id="blank" icon="blank" />
          <Act small id="unkey" icon="unkey" />
          <View class="w-2" />
          <Act small id="more" icon="more" />
          <Act small id="fewer" icon="fewer" />
        </View>
      </View>
      <Scroll class="flex-1">
        <View class="flex-row">
          <View style={{ width: NAMES }}>
            <View class="pl-3 pr-1 flex-row items-center" style={{ height: RULER }}>
              <Text class="flex-1 text-xs text-muted-foreground">Layers</Text>
              <IconButton small icon="plus" label="Add a layer" side="top" onPress={() => run({ do: "add_layer" })} />
              <IconButton small icon="trash" label="Remove the layer" side="top" off={layers().length < 2} onPress={() => run({ do: "remove_layer", layer: scene()?.layer })} />
            </View>
            <Each of={layers()} key={(l) => l.id}>{(l) => <LayerName layer={l()} />}</Each>
          </View>
          <Scroll
            horizontal
            class="flex-1"
            ref={(r: ScrollRef) => (scroll = r)}
            onScroll={(e) => (view.set({ left: e.offset.x, width: e.size.width }), void followBox())}
            onLayout={({ bounds }) => {
              view.set({ left: untracked(view).left, width: bounds.size.width });
              untracked(follow);
            }}
          >
            <View style={{ width: length() * CELL + 40 }}>
              <Stripes />
              <Ruler />
              <Each of={layers()} key={(l) => l.id}>{(l) => <Track layer={l()} />}</Each>
              <View class="absolute rounded-sm bg-primary/35" style={{ pointerEvents: "none", left: (now() - 1) * CELL, top: 0, width: CELL, height: RULER }} />
              <View class="absolute bg-primary" style={{ pointerEvents: "none", left: (now() - 1) * CELL + CELL / 2 - 1, top: RULER, width: 2, height: layers().length * ROW }} />
            </View>
          </Scroll>
        </View>
      </Scroll>
      <Handle row label="Resize the timeline" class="left-0 right-0 -top-1 h-2" onMove={(by) => height.update((h) => Math.min(420, Math.max(110, h - by)))} />
    </View>
  );
}
