// A map in a pane: the map itself, what can be shown over it, and its layers. Nothing here changes the file.
import { computed, effect, gpuView, pixelRatio, Scroll, signal, Text, untracked, View, type ViewRef, type WheelEvent } from "nsh";
import { Menu, MenuSeparator } from "nsh/base";
import { keyOf } from "./commands";
import { Icon } from "./icons";
import { askMap, editorOf, goToMistake, mapCloser, mapFurther, mapOf, mapRevision, pointAt, roomFor, under } from "./map.ts";
import { setting } from "./settings";
import { focusMode, nameOf } from "./tabs";
import { Button, IconButton, Item, POPUP, RING } from "./ui";

const Surface = gpuView<{
  path: string; revision: number; ratio: number;
  /** The editor's overlays: the cell under the pointer, the grid, the overlay, the layer drawn on, the tool, the tile
   * in hand and the selection. They ask the view for a new picture. */
  pointer: [number, number] | null; grid: boolean; overlay: string | null; layer: string | null; tool: string; tile: string | null;
  selection: [[number, number], [number, number]] | null;
  }>("strobe/map", { props: ["path", "revision", "ratio", "pointer", "grid", "overlay", "layer", "tool", "tile", "selection"] });
const ROW = 26;

/** What is wrong, over the text or over the last map that could be read. */
export function MapMistake(props: { path: string }) {
  const wrong = computed(() => mapOf(props.path)?.wrong, { equals: (a, b) => a?.line === b?.line && a?.says === b?.says });
  return (
    <View>
      {wrong() ? (
        <View role="alert" class="px-4 py-2 flex-row items-center gap-3 bg-muted">
          <Icon name="warn" size={15} class="tint-primary" />
          <Text class="flex-1 min-w-0 text-sm text-foreground">{`Line ${wrong()!.line}: ${wrong()!.says}`}</Text>
          <Button label="Go to the line" onPress={() => goToMistake(props.path)} />
        </View>
      ) : null}
    </View>
  );
}

/** Which overlay is on, and choosing another. */
export function ShowMenu(props: { path: string }) {
  const s = () => mapOf(props.path);
  const columns = computed(() => s()?.columns ?? [], { equals: (a, b) => a.join("\n") === b.join("\n") });
  const now = () => (s()?.from ? "From here" : s()?.heights ? "Heights" : (s()?.column ?? ""));
  return (
    <Menu
      popupClass={POPUP}
      align="start"
      offset={4}
      trigger={
        <View role="button" accessibilityLabel="Show" accessibilityValue={{ text: now() || "nothing" }} class={`h-7 pl-2.5 pr-1.5 flex-row items-center gap-1 rounded-md bg-muted hover:bg-accent ${RING}`}>
          <Text class="text-sm text-foreground">{now() ? `Show: ${now()}` : "Show"}</Text>
          <Icon name="down" size={14} />
        </View>
      }
    >
      <Scroll class="max-h-[400px]">
        <Item label="Nothing" onSelect={() => askMap(props.path, { do: "show", column: null })} />
        {columns().map((c) => <Item label={c} onSelect={() => askMap(props.path, { do: "show", column: c })} />)}
        <MenuSeparator class="my-1 h-px bg-border" />
        <Item label="From here" onSelect={() => askMap(props.path, { do: "from" })} />
      </Scroll>
    </Menu>
  );
}

/** What the colors mean, or what there is to press. */
function Legend(props: { path: string }) {
  const s = () => mapOf(props.path);
  const words = computed(() => s()?.words ?? [], { equals: (a, b) => JSON.stringify(a) === JSON.stringify(b) });
  const from = computed(() => {
    const f = s()?.from;
    return !f ? "" : f.cell ? `${f.count} ${f.count === 1 ? "cell" : "cells"} from column ${f.cell[0]}, row ${f.cell[1]}` : "Press a cell to see where one can walk from it.";
  });
  return (
    <View class="absolute left-3 top-3 right-3 items-start gap-2" style={{ pointerEvents: "none" }}>
      {s()?.note ? <Text class="px-2.5 py-1.5 rounded-lg border border-border bg-popover text-xs text-foreground">{s()!.note}</Text> : null}
      {from() ? <Text testID="from" class="px-2.5 py-1.5 rounded-lg border border-border bg-popover text-xs text-foreground">{from()}</Text> : null}
      {words().length ? (
        <View testID="words" class="px-2.5 py-1.5 gap-1 rounded-lg border border-border bg-popover">
          {words().map((w) => (
            <View class="flex-row items-center gap-2">
              <View class="w-3 h-3 rounded-sm" style={{ backgroundColor: w.color }} />
              <Text class="text-xs text-foreground">{w.word}</Text>
            </View>
          ))}
          {s()?.more ? <Text class="text-xs text-muted-foreground">{`and ${s()!.more} more`}</Text> : null}
        </View>
      ) : null}
    </View>
  );
}

function Canvas(props: { path: string }) {
  let area: ViewRef | undefined;
  /** What the editor of this map says, for the overlays the view draws over it. */
  const editor = computed(() => editorOf(props.path));
  /** The cell under the pointer and the selection, as the view wants them. */
  const pointerProp = computed(() => { const e = editorOf(props.path); return e?.pointer ? ([e.pointer.column, e.pointer.row] as [number, number]) : null; });
  const selectionProp = computed(() => { const e = editorOf(props.path); return e?.selection ? ([e.selection.from, e.selection.to] as [[number, number], [number, number]]) : null; });
  /** Space is held, so the pointer moves the map. */
  const space = signal(false);
  let last: { x: number; y: number } | null = null;
  let size = { width: 0, height: 0 };
  const ratio = computed(() => pixelRatio());
  effect(() => {
    const now = ratio();
    if (size.width) untracked(() => roomFor(props.path, size.width, size.height, now));
  });
  const move = (x: number, y: number) => {
    if (last && (x !== last.x || y !== last.y)) askMap(props.path, { do: "move", x: x - last.x, y: y - last.y });
    last = { x, y };
  };
  const zoom = (by: number, at: { x: number; y: number }) => askMap(props.path, { do: "zoom", by, x: at.x, y: at.y });
  const wheel = (e: WheelEvent) => e.delta.y && zoom(e.deltaMode === "lines" ? 1.2 ** -Math.sign(e.delta.y) : Math.exp(-e.delta.y / 200), e.position);
  const asking = computed(() => !!mapOf(props.path)?.from);
  let dragging = false;
  setTimeout(() => area?.focus());
  return (
    <View
      ref={(r: ViewRef) => (area = r)}
      testID="map"
      focusable
      captureKeys={["space"]}
      accessibilityLabel={nameOf(props.path)}
      class="flex-1 min-h-0 overflow-hidden"
      style={{ cursor: space() ? "grab" : asking() ? "crosshair" : "default", backgroundColor: setting<string>("stage.around") }}
      onKeyDown={(e) => e.key === " " && space.set(true)}
      onKeyUp={(e) => e.key === " " && space.set(false)}
      onBlur={() => space.set(false)}
      // A press asks for the way from a cell. It counts from the moment the button goes down, below.
      onPress={() => {}}
      onLayout={({ bounds }) => {
        size = bounds.size;
        roomFor(props.path, size.width, size.height, untracked(ratio));
      }}
      onWheel={wheel}
      onPinch={(e) => zoom(1 + e.delta, e.position)}
      onMouseMove={(e) => {
        if (e.pressedButton === "middle") move(e.position.x, e.position.y);
        else if (!dragging) last = null;
        pointAt({ path: props.path, x: e.position.x, y: e.position.y });
      }}
      onMouseLeave={() => pointAt(null)}
      onTouchStart={(e) => {
        area?.focus();
        dragging = untracked(space) || e.changedTouches[0]?.pointerType === "touch";
        last = { x: e.locationX, y: e.locationY };
        if (!dragging && untracked(asking)) askMap(props.path, { do: "press", x: e.locationX, y: e.locationY });
      }}
      onTouchMove={(e) => dragging && move(e.locationX, e.locationY)}
      onTouchEnd={() => (dragging = false)}
      onTouchCancel={() => (dragging = false)}
    >
      <Surface
        class="flex-1 min-h-0"
        path={props.path}
        revision={mapRevision()}
        ratio={ratio()}
        pointer={pointerProp()}
        grid={editor()?.grid ?? false}
        overlay={editor()?.overlay ?? null}
        layer={editor()?.layer ?? null}
        tool={editor()?.tool ?? ""}
        tile={editor()?.tile ?? null}
        selection={selectionProp()}
      />
    </View>
  );
}

/** Closer, further, and all of it. */
function Zoom(props: { path: string }) {
  const percent = () => `${Math.round((mapOf(props.path)?.zoom ?? 1) * 100)}%`;
  return (
    <View class="absolute right-3 bottom-3 h-8 px-1 flex-row items-center rounded-lg border border-border bg-popover">
      <IconButton small icon="minus" label="Further" keys={keyOf("further")} side="top" onPress={() => mapFurther(props.path)} />
      <View role="button" accessibilityLabel="Show the whole map" accessibilityValue={{ text: percent() }} onPress={() => askMap(props.path, { do: "whole" })} class={`h-6 min-w-14 px-1.5 items-center justify-center rounded-md hover:bg-muted ${RING}`}>
        <Text class="text-xs text-foreground">{percent()}</Text>
      </View>
      <IconButton small icon="plus" label="Closer" keys={keyOf("closer")} side="top" onPress={() => mapCloser(props.path)} />
    </View>
  );
}

function Eye(props: { name: string; on: boolean; onPress: () => void }) {
  return (
    <View class="pl-3 pr-1.5 flex-row items-center hover:bg-muted" style={{ height: ROW }}>
      <Text class="flex-1 min-w-0 text-sm truncate" classList={{ "text-foreground": props.on, "text-muted-foreground": !props.on }}>{props.name}</Text>
      <IconButton small icon={props.on ? "eye" : "hidden"} label={`${props.on ? "Hide" : "Show"} ${props.name}`} side="top" onPress={props.onPress} />
    </View>
  );
}

/** The layers, the front one on top. An eye is only for looking. */
function Layers(props: { path: string }) {
  const s = () => mapOf(props.path);
  const layers = computed(() => s()?.layers ?? [], { equals: (a, b) => JSON.stringify(a) === JSON.stringify(b) });
  return (
    <View accessibilityLabel="Layers" class="shrink-0 bg-card border-t border-border">
      <View class="h-6 px-3 justify-center"><Text class="text-xs font-semibold text-muted-foreground">Layers</Text></View>
      <Scroll class="max-h-[182px]">
        {layers().map((l) => <Eye name={l.name} on={l.on} onPress={() => askMap(props.path, { do: "layer", id: l.id, on: !l.on })} />)}
        <Eye name="Objects" on={!!s()?.objects} onPress={() => askMap(props.path, { do: "objects", on: !s()?.objects })} />
        <Eye name="Heights" on={!!s()?.heights} onPress={() => askMap(props.path, { do: "heights", on: !s()?.heights })} />
      </Scroll>
    </View>
  );
}

export function MapPage(props: { path: string }) {
  return (
    <View class="flex-1 min-h-0">
      <View class="flex-1 min-h-0">
        <Canvas path={props.path} />
        <Legend path={props.path} />
        <Zoom path={props.path} />
      </View>
      {focusMode() ? null : <Layers path={props.path} />}
    </View>
  );
}

const plural = (n: number, one: string) => `${n} ${one}${n === 1 ? "" : "s"}`;
/** About the map for the footer: the cell under the pointer, then its size and view. */
export function mapFacts(path: string): string[] {
  const s = mapOf(path);
  if (!s) return [];
  const c = under()?.path === path ? under()!.cell : null;
  const cell = c ? [`Column ${c.column}, row ${c.row}`, `Height ${c.height}`, c.tiles.map((t) => `${t.layer}: ${t.tile}`).join(", "), c.objects.join(", ")] : [];
  return [...cell.filter(Boolean), `${plural(s.size[0], "column")}, ${plural(s.size[1], "row")}`, s.view === "square" ? "Square" : "Isometric"];
}
