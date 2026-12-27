// Layers and frames. A dot is a drawn frame; a filled bar means the app makes the frames in between.
import { computed, effect, Scroll, signal, Text, untracked, View, type ScrollRef } from "nsh";
import { Input } from "nsh/base";
import { playFrame, playing, run, scene, type Ease, type Layer } from "./studio";
import { Button, Field, Heading } from "./ui";

const CELL = 14;
const ROW = 30;
const EASES: { id: Ease | null; label: string }[] = [
  { id: null, label: "Hold" },
  { id: "linear", label: "Steady" },
  { id: "smooth", label: "Smooth" },
  { id: "in", label: "Speed up" },
  { id: "out", label: "Slow down" },
];
/** The part of the timeline in view, in points. Only that much is built: an animation can have thousands of frames. */
const view = signal({ left: 0, width: 1500 });
/** The first and last frame to build, in steps, so scrolling a little builds nothing new. */
const near = computed(() => Math.floor(view().left / 700));
const first = () => (near() - 1) * 50 + 1;
const last = () => first() + 100 + Math.ceil(view().width / CELL / 50 + 1) * 50;
const now = () => (playing() ? playFrame() : (scene()?.frame ?? 1));

function LayerName(props: { layer: Layer }) {
  const naming = signal(false);
  const name = signal(props.layer.name);
  const rename = () => {
    if (naming() && name().trim() && name() !== props.layer.name) run({ do: "rename_layer", layer: props.layer.id, name: name() });
    naming.set(false);
  };
  return (
    <View
      class="pl-3 pr-1 flex-row items-center border-b border-border"
      classList={{ "bg-muted": scene()?.layer === props.layer.id }}
      style={{ height: ROW }}
      role="button"
      accessibilityLabel={`Layer ${props.layer.name}`}
      onPress={(e) => (e.clickCount === 2 ? naming.set(true) : run({ do: "set_layer", layer: props.layer.id }))}
    >
      {naming() ? (
        <Input autoFocus selectTextOnFocus class="flex-1 text-sm text-foreground" accessibilityLabel="Layer name" value={name()} onChange={({ value }) => name.set(value)} onSubmit={rename} onBlur={rename} />
      ) : (
        <Text class="flex-1 min-w-0 text-sm text-foreground">{props.layer.name}</Text>
      )}
      <Toggle label={props.layer.hidden ? "Show" : "Hide"} on={props.layer.hidden} onPress={() => run({ do: "layer_flags", layer: props.layer.id, hidden: !props.layer.hidden })} />
      <Toggle label={props.layer.locked ? "Unlock" : "Lock"} on={props.layer.locked} onPress={() => run({ do: "layer_flags", layer: props.layer.id, locked: !props.layer.locked })} />
    </View>
  );
}

function Toggle(props: { label: string; on: boolean; onPress: () => void }) {
  return (
    <View onPress={props.onPress} role="button" accessibilityLabel={props.label} class="h-6 px-1.5 justify-center rounded hover:bg-background">
      <Text class="text-xs" classList={{ "text-foreground": props.on, "text-muted-foreground": !props.on }}>{props.label}</Text>
    </View>
  );
}

function Track(props: { layer: Layer; length: number }) {
  const spans = () =>
    props.layer.keys
      .filter((k) => k.at <= props.length)
      .map((k, i, all) => ({ ...k, end: Math.min(all[i + 1]?.at ?? props.length + 1, props.length + 1) }))
      .filter((k) => k.end >= first() && k.at <= last());
  return (
    <View
      class="border-b border-border"
      style={{ height: ROW }}
      accessibilityLabel={`Frames of ${props.layer.name}`}
      onTouchStart={(e) => {
        run({ do: "set_layer", layer: props.layer.id });
        run({ do: "set_frame", frame: Math.max(1, Math.floor(e.locationX / CELL) + 1) });
      }}
    >
      {spans().map((k) => (
        <View
          class="absolute rounded"
          classList={{ "bg-primary/40": !!k.tween, "bg-muted": !k.tween && !k.empty }}
          style={{ left: (k.at - 1) * CELL + 1, top: 6, width: Math.max((k.end - k.at) * CELL - 2, 2), height: ROW - 13 }}
        >
          <View class="absolute rounded-full" classList={{ "bg-foreground": !k.empty, "border border-muted-foreground": k.empty }} style={{ left: 2, top: 4, width: 8, height: 8 }} />
        </View>
      ))}
    </View>
  );
}

function Ruler(props: { length: number }) {
  const step = 6;
  const seek = (x: number) => run({ do: "set_frame", frame: Math.max(1, Math.floor(x / CELL) + 1) });
  return (
    <View
      class="border-b border-border"
      style={{ height: 24 }}
      accessibilityLabel="Frame ruler"
      onTouchStart={(e) => seek(e.locationX)}
      onMouseMove={(e) => e.pressedButton === "left" && seek(e.position.x)}
    >
      {Array.from({ length: Math.ceil(props.length / step) }, (_, i) => (i ? i * step : 1)).filter((f) => f >= first() && f <= last()).map((f) => (
        <Text class="absolute text-xs text-muted-foreground" style={{ left: (f - 1) * CELL + 2, top: 4 }}>{String(f)}</Text>
      ))}
    </View>
  );
}

export function Timeline() {
  const all = computed(() => scene()?.layers);
  const layers = computed(() => [...(all() ?? [])].reverse());
  const length = computed(() => scene()?.length ?? 1);
  let scroll: ScrollRef | undefined;
  // Keeps the current frame in view.
  effect(() => {
    const x = (now() - 1) * CELL;
    untracked(() => {
      const { left, width } = view();
      if (x < left || x > left + width - CELL * 2) scroll?.scrollTo({ x: Math.max(0, x - CELL * 4), animated: false });
    });
  });
  return (
    <View class="h-[250px] overflow-hidden border-t border-border">
      <View class="min-h-11 px-3 py-1 flex-row flex-wrap items-center gap-1 border-b border-border">
        <Text class="w-[190px] text-sm text-foreground">{`Frame ${now()} of ${length()}  (${((now() - 1) / (scene()?.fps ?? 24)).toFixed(2)}s)`}</Text>
        <Button label="Add drawing" hint="Add a drawing on this frame (F6)" off={!!scene()?.onKey} onPress={() => run({ do: "add_key" })} />
        <Button label="Add empty" hint="Add an empty drawing on this frame (F7)" off={!!scene()?.onKey} onPress={() => run({ do: "add_key", empty: true })} />
        <Button label="Remove drawing" off={!scene()?.onKey} onPress={() => run({ do: "remove_key" })} />
      </View>
      <Scroll class="flex-1">
        <View class="flex-row">
          <View class="w-[200px] border-r border-border">
            <View class="pl-3 pr-1 flex-row items-center justify-between border-b border-border" style={{ height: 24 }}>
              <Text class="text-xs text-muted-foreground">Layers</Text>
              <View class="flex-row">
                <Toggle label="Add layer" on onPress={() => run({ do: "add_layer" })} />
                <Toggle label="Remove" on={layers().length > 1} onPress={() => run({ do: "remove_layer", layer: scene()?.layer })} />
              </View>
            </View>
            {layers().map((l) => <LayerName layer={l} />)}
          </View>
          <Scroll horizontal class="flex-1" ref={(r: ScrollRef) => (scroll = r)} onScroll={(e) => view.set({ left: e.offset.x, width: e.size.width })} onLayout={({ bounds }) => view.set({ left: untracked(view).left, width: bounds.size.width })}>
            <View style={{ width: length() * CELL + 40 }}>
              <Ruler length={length()} />
              {layers().map((l) => <Track layer={l} length={length()} />)}
              <View class="absolute bg-primary/30" style={{ pointerEvents: "none", left: (now() - 1) * CELL, top: 0, width: CELL, height: 24 + layers().length * ROW }} />
            </View>
          </Scroll>
        </View>
      </Scroll>
    </View>
  );
}

/** How the drawing here turns into the next one. */
export function InBetween() {
  const can = computed(() => !!scene()?.canTween);
  return (
    <View class="gap-1">
      <Heading text="In between" />
      {can() ? (
        <View class="-mx-2 flex-row flex-wrap">
          {EASES.map((e) => (
            <Button label={e.label} hint={`In between: ${e.label}`} on={scene()?.tween === e.id} onPress={() => run({ do: "set_tween", tween: e.id })} />
          ))}
        </View>
      ) : (
        <Text class="text-xs text-muted-foreground">Go to a later frame and change the drawing. Then choose how it gets there.</Text>
      )}
    </View>
  );
}

/** The scene's own settings, shown while nothing is selected. */
export function SceneFields() {
  const number = (command: string, name: string) => (v: string) => run({ do: command, [name]: Number(v) || 0 });
  return (
    <View class="gap-3">
      <View class="flex-row gap-2">
        <Field label="Frames" value={String(length_())} onCommit={number("set_length", "length")} />
        <Field label="Per second" value={String(scene()?.fps ?? 24)} onCommit={number("set_fps", "fps")} />
      </View>
      <Field label="Background" value={scene()?.background ?? ""} onCommit={(color) => run({ do: "set_background", color })} />
    </View>
  );
}
const length_ = () => scene()?.length ?? 1;
