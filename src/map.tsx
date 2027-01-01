// A map being edited: the canvas with its tools at the left, the layers and tiles at the bottom, and the properties at
// the right. How a map is drawn, moved and changed is the engine's; this page sends it commands and reads its state.
import { cleanup, computed, effect, gpuView, Image, pixelRatio, Scroll, signal, Text, untracked, View, type KeyEvent, type Point, type ViewRef, type WheelEvent } from "nsh";
import { Input, Menu, MenuSeparator } from "nsh/base";
import { keyOf } from "./commands";
import { Icon, type IconName } from "./icons";
import { askMap, closeEditor, editorOf, editMap, goToMistake, mapCloser, mapFurther, mapOf, mapRevision, openEditor, pictureUrl, pointAt, roomFor, stamps, tilesOf, under, type EditorLayer, type MapTool, type TileInfo } from "./map.ts";
import { noteOnCells } from "./notes.ts";
import { setting } from "./settings";
import { notes } from "./studio";
import { focusMode, nameOf, open } from "./tabs";
import { Button, Conflict, IconButton, Item, Line, POPUP, RING, Scrub, Section } from "./ui";

const Surface = gpuView<{
  path: string; revision: number; ratio: number;
  /** The editor's overlays: the cell under the pointer, the grid, the overlay, the layer drawn on, the tool, the tile
   * in hand and the selection. They ask the view for a new picture. */
  pointer: [number, number] | null; grid: boolean; overlay: string | null; layer: string | null; tool: string; tile: string | null;
  selection: [[number, number], [number, number]] | null;
  /** The areas of notes on this map, each [x, y, w, h] in cells, drawn as a yellow outline. */
  notes: [number, number, number, number][];
  }>("strobe/map", { props: ["path", "revision", "ratio", "pointer", "grid", "overlay", "layer", "tool", "tile", "selection", "notes"] });
const ROW = 26;
/** The tools of the map editor, in the order the plan lists them, with the key each comes with. */
const MAP_TOOLS: { id: MapTool; label: string; key: string; icon: IconName }[] = [
  { id: "pencil", label: "Pencil", key: "b", icon: "pencil" },
  { id: "box", label: "Box", key: "r", icon: "rect" },
  { id: "line", label: "Line", key: "n", icon: "line" },
  { id: "fill", label: "Fill", key: "g", icon: "fill" },
  { id: "eraser", label: "Eraser", key: "e", icon: "eraser" },
  { id: "pick", label: "Pick", key: "i", icon: "pick" },
  { id: "select", label: "Select", key: "m", icon: "select" },
  { id: "height", label: "Height", key: "u", icon: "height" },
  { id: "pan", label: "Pan", key: "h", icon: "pan" },
];

// The map's own keys. The scene's keys are off while a map is in front (commands.ts), so these do not clash with them.
const TOOL_KEYS: Record<string, MapTool> = {
  b: "pencil",
  r: "box",
  n: "line",
  g: "fill",
  e: "eraser",
  i: "pick",
  m: "select",
  u: "height",
  h: "pan",
};
const MAP_KEYS = [...Object.keys(TOOL_KEYS), "z", "1", "2", "3", "4", "5", "6", "7", "8", "9", ",", "."];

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
  /** The areas of the notes on this map, each [x, y, w, h] in cells, which the view draws as a yellow outline. */
  const notesProp = computed(() => notes().filter((n) => n.path === props.path && !n.gone && n.on?.cells).map((n) => (n.on!.cells ?? []) as [number, number, number, number]));
  /** The right-click menu's place, and the selection as [x, y, w, h] in cells for a note. */
  const menu = signal<Point | null>(null);
  const cellsOf = computed(() => { const s = editorOf(props.path)?.selection; return s ? [Math.min(s.from[0], s.to[0]), Math.min(s.from[1], s.to[1]), Math.abs(s.to[0] - s.from[0]) + 1, Math.abs(s.to[1] - s.from[1]) + 1] as [number, number, number, number] : null; });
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
  /** The editor is drawing: the left button is down on the canvas with a drawing tool. */
  let drawing = false;
  /** Sends the pointer to the editor, with the room the view is shown in, so picking and drawing agree. */
  const pointer = (phase: "down" | "move" | "up", x: number, y: number, e?: { modifiers?: { shift?: boolean; alt?: boolean } }) => {
    editMap(props.path, { do: "pointer", phase, x, y, w: size.width, h: size.height, shift: !!e?.modifiers?.shift, alt: !!e?.modifiers?.alt });
  };
  /** The map's keys: the tools, zoom in, picking a layer with a number, and turning the stamp in hand. */
  const key = (e: KeyEvent) => {
    if (e.key === " ") return space.set(true);
    // A held Ctrl or the platform key belongs to the window: mod+1 is its own size, not a layer.
    if (e.modifiers.control || e.modifiers.platform) return;
    // Shift+H flips the stamp in hand over; H alone is the pan tool, so this is read first.
    if (e.key === "h" && e.modifiers.shift) return editMap(props.path, { do: "flip" });
    const tool = TOOL_KEYS[e.key];
    if (tool) return editMap(props.path, { do: "tool", tool });
    if (e.key === "z") return mapCloser(props.path);
    if (e.key === ",") return editMap(props.path, { do: "turn_back" });
    if (e.key === ".") return editMap(props.path, { do: "turn" });
    if (/^[1-9]$/.test(e.key)) {
      const layer = editorOf(props.path)?.layers[Number(e.key) - 1];
      if (layer) editMap(props.path, { do: "set_layer", layer: layer.id });
    }
  };
  setTimeout(() => area?.focus());
  return (
    <View
      ref={(r: ViewRef) => (area = r)}
      testID="map"
      focusable
      captureKeys={["space", ...MAP_KEYS]}
      accessibilityLabel={nameOf(props.path)}
      class="flex-1 min-h-0 overflow-hidden"
      style={{ cursor: space() ? "grab" : asking() ? "crosshair" : "default", backgroundColor: setting<string>("stage.around") }}
      onKeyDown={key}
      onKeyUp={(e) => e.key === " " && space.set(false)}
      onBlur={() => space.set(false)}
      // A press on the canvas, as a click or a tap: while asking for the way from a cell it names that cell.
      onPress={(e) => {
        if (untracked(asking)) askMap(props.path, { do: "press", x: e.position.x, y: e.position.y });
      }}
      onPressDown={(e) => {
        area?.focus();
        if (untracked(space) || untracked(asking)) return;
        drawing = true;
        last = { x: e.position.x, y: e.position.y };
        pointer("down", e.position.x, e.position.y, e);
      }}
      onLayout={({ bounds }) => {
        size = bounds.size;
        roomFor(props.path, size.width, size.height, untracked(ratio));
      }}
      onWheel={wheel}
      onPinch={(e) => zoom(1 + e.delta, e.position)}
      onMouseMove={(e) => {
        const { x, y } = e.position;
        if (e.pressedButton === "middle") move(x, y);
        else if (drawing && e.pressedButton === "left") pointer("move", x, y, e);
        else { if (!dragging) last = null; pointAt({ path: props.path, x, y }); }
      }}
      onMouseUp={(e) => {
        if (drawing && e.button === "left") { pointer("up", e.position.x, e.position.y, e); drawing = false; }
        else if (dragging && e.pressedButton !== "middle") { /* panning ends on its own */ }
      }}
      onMouseLeave={() => pointAt(null)}
      onContextMenu={(e) => menu.set(e.position)}
      onTouchStart={(e) => {
        area?.focus();
        const touch = e.changedTouches[0]?.pointerType === "touch";
        if (untracked(space) || touch) {
          dragging = true;
          last = { x: e.locationX, y: e.locationY };
        } else if (untracked(asking)) {
          askMap(props.path, { do: "press", x: e.locationX, y: e.locationY });
        } else {
          drawing = true;
          last = { x: e.locationX, y: e.locationY };
          pointer("down", e.locationX, e.locationY, e);
        }
      }}
      onTouchMove={(e) => {
        if (dragging) move(e.locationX, e.locationY);
        else if (drawing) pointer("move", e.locationX, e.locationY, e);
      }}
      onTouchEnd={(e) => {
        if (drawing) { pointer("up", e.locationX, e.locationY, e); drawing = false; }
        dragging = false;
      }}
      onTouchCancel={() => {
        if (drawing) { pointer("up", last?.x ?? 0, last?.y ?? 0); drawing = false; }
        dragging = false;
      }}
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
        notes={notesProp()}
      />
      <Menu popupClass={POPUP} open={!!menu()} onOpenChange={({ open }) => !open && menu.set(null)} offset={0}
        class="absolute w-px h-px" style={{ left: menu()?.x ?? 0, top: menu()?.y ?? 0, pointerEvents: "none" }}
        trigger={<View class="w-px h-px" />}>
        <Item label="Note" off={!cellsOf()} onSelect={() => { const c = cellsOf(); menu.set(null); if (c) noteOnCells(props.path, c); }} />
      </Menu>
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

// ---- the tools at the left ----

function MapTools(props: { path: string }) {
  const tool = computed(() => editorOf(props.path)?.tool ?? "");
  return (
    <View role="toolbar" accessibilityLabel="Map tools" class="w-11 py-2 items-center gap-1 bg-background">
      {MAP_TOOLS.map((t) => (
        <IconButton icon={t.icon} label={t.label} keys={t.key} side="right" strong on={tool() === t.id} onPress={() => editMap(props.path, { do: "tool", tool: t.id })} />
      ))}
    </View>
  );
}

// ---- the layers, as in the timeline ----

/** One layer of the map being edited: its name, its eye, its lock, and a drag to move it. */
function LayerRow(props: { path: string; layer: EditorLayer; at: number }) {
  const naming = signal(false);
  const name = signal("");
  const e = () => editorOf(props.path);
  const rename = () => {
    if (naming() && name().trim() && name() !== props.layer.name) editMap(props.path, { do: "rename_layer", layer: props.layer.id, name: name() });
    naming.set(false);
  };
  const flags = (patch: Record<string, unknown>) => editMap(props.path, { do: "layer_flags", layer: props.layer.id, ...patch });
  return (
    <View
      class="pl-3 pr-1 flex-row items-center"
      classList={{ "bg-accent": e()?.layer === props.layer.id, "hover:bg-muted": e()?.layer !== props.layer.id }}
      style={{ height: ROW }}
      role="button"
      accessibilityLabel={`Layer ${props.layer.name}`}
      dragValue={{ layer: props.layer.id }}
      canDrop={(v) => typeof v === "object" && v !== null && "layer" in v}
      onDrop={({ value }) => {
        const from = (value as { layer: string }).layer;
        if (from === props.layer.id) return;
        const all = e()?.layers ?? [];
        if (!all.some((l) => l.id === from)) return;
        // The list is front first; the engine counts from the bottom, so the place is turned around.
        editMap(props.path, { do: "move_layer", layer: from, to: all.length - 1 - props.at });
      }}
      onPress={(ev) => {
        if (ev.clickCount !== 2) return editMap(props.path, { do: "set_layer", layer: props.layer.id });
        name.set(props.layer.name);
        naming.set(true);
      }}
    >
      {naming() ? (
        <Input autoFocus selectTextOnFocus class="h-6 flex-1 min-w-0 px-1 rounded bg-input text-sm text-foreground" accessibilityLabel="Layer name" value={name()} onChange={({ value }) => name.set(value)} onSubmit={rename} onBlur={rename} />
      ) : (
        <Text class="flex-1 min-w-0 text-sm text-foreground truncate">{props.layer.name}</Text>
      )}
      <IconButton small icon={props.layer.hidden ? "hidden" : "eye"} label={`${props.layer.hidden ? "Show" : "Hide"} ${props.layer.name}`} side="top" onPress={() => flags({ hidden: !props.layer.hidden })} />
      <IconButton small icon={props.layer.locked ? "lock" : "unlock"} label={`${props.layer.locked ? "Unlock" : "Lock"} ${props.layer.name}`} side="top" onPress={() => flags({ locked: !props.layer.locked })} />
    </View>
  );
}

/** The layers of the map being edited, the front one on top, as in the timeline's rows. */
function MapLayers(props: { path: string }) {
  const layers = computed(() => editorOf(props.path)?.layers ?? [], { equals: (a, b) => JSON.stringify(a) === JSON.stringify(b) });
  return (
    <View accessibilityLabel="Layers" class="w-[220px] shrink-0 bg-card border-t border-r border-border">
      <View class="h-6 px-3 justify-center flex-row items-center">
        <Text class="flex-1 text-xs font-semibold text-muted-foreground">Layers</Text>
        <IconButton small icon="plus" label="New layer" side="top" onPress={() => editMap(props.path, { do: "add_layer", name: "Layer" })} />
      </View>
      <Scroll class="max-h-[182px]">
        {layers().map((l, i) => <LayerRow path={props.path} layer={l} at={i} />)}
      </Scroll>
    </View>
  );
}

// ---- the tiles of the set ----

/** One tile of the set: its picture, its name, and a press that takes it into the hand. */
function TileCell(props: { path: string; tile: TileInfo }) {
  const inHand = computed(() => editorOf(props.path)?.tile === props.tile.name);
  const url = pictureUrl(props.tile);
  return (
    <View
      class="w-[60px] items-center gap-0.5 p-1 rounded-md hover:bg-muted"
      role="button"
      accessibilityLabel={`Tile ${props.tile.name}`}
      accessibilityState={{ selected: inHand() }}
      classList={{ "bg-accent": inHand() }}
      onPress={() => editMap(props.path, { do: "hold", tile: props.tile.name })}
    >
      {url ? (
        <Image src={url} fadeDuration={0} style={{ width: 48, height: 48 }} />
      ) : (
        <View class="w-12 h-12 items-center justify-center rounded border border-border bg-muted">
          <Text class="text-sm text-muted-foreground">{props.tile.letter || props.tile.name.slice(0, 1)}</Text>
        </View>
      )}
      <Text class="w-full text-center text-[10px] text-muted-foreground truncate">{props.tile.name}</Text>
    </View>
  );
}

/** Every tile of the set, with a field to search and a menu to open the set. */
function MapTiles(props: { path: string }) {
  const tiles = computed(() => { const set = editorOf(props.path)?.tiles; return set ? tilesOf(set) : []; }, { equals: (a, b) => a === b });
  const search = signal("");
  const shown = computed(() => {
    const q = search().trim().toLowerCase();
    return q ? tiles().filter((t) => t.name.toLowerCase().includes(q) || t.letter.toLowerCase() === q) : tiles();
  });
  const set = computed(() => editorOf(props.path)?.tiles ?? "");
  return (
    <View accessibilityLabel="Tiles" class="flex-1 min-w-0 bg-card border-t border-border">
      <View class="h-6 px-3 flex-row items-center gap-2">
        <Text class="shrink-0 text-xs font-semibold text-muted-foreground">Tiles</Text>
        <View class="flex-1 min-w-0 max-w-[220px]">
          <Input class="h-5 px-2 rounded bg-input text-xs text-foreground" accessibilityLabel="Search tiles" placeholder="Search" value={search()} onChange={({ value }) => search.set(value)} />
        </View>
        <View class="flex-1" />
        {set() ? (
          <Menu
            popupClass={POPUP}
            align="end"
            offset={4}
            trigger={<IconButton small icon="dots" label="Tile set menu" side="top" onPress={() => {}} />}
          >
            <Item label="Open the tile set" onSelect={() => open(set())} />
          </Menu>
        ) : null}
      </View>
      <Scroll class="max-h-[182px]">
        <View class="flex-row flex-wrap gap-1 p-1">
          {shown().map((t) => <TileCell path={props.path} tile={t} />)}
        </View>
      </Scroll>
      {stamps().length > 0 ? (
        <View class="border-t border-border">
          <View class="h-6 px-3 flex-row items-center">
            <Text class="text-xs font-semibold text-muted-foreground">Stamps</Text>
          </View>
          <Scroll class="max-h-[72px]">
            <View class="flex-row flex-wrap gap-1 p-1">
              {stamps().map((path) => (
                <View accessibilityLabel={`Stamp ${stampName(path)}`} class="px-2 py-1 rounded bg-input">
                  <Text class="text-xs text-foreground">{stampName(path)}</Text>
                </View>
              ))}
            </View>
          </Scroll>
        </View>
      ) : null}
    </View>
  );
}

/** The name of a saved stamp, from the end of its path. */
const stampName = (path: string) => (path.split("/").pop() ?? path).replace(/\.stamp\.yaml$/, "");

// ---- the properties ----

/** The nine squares that say where the old map goes in a new one. */
function ResizeAsk(props: { path: string; cols: number; rows: number; onDone: () => void }) {
  const w = signal(Math.max(1, props.cols + 4));
  const h = signal(Math.max(1, props.rows + 4));
  const spot = signal(4);
  const dx = (spot() % 3) - 1;
  const dy = Math.floor(spot() / 3) - 1;
  const done = () => {
    editMap(props.path, { do: "resize", size: [w(), h()], at: [-dx, -dy] });
    props.onDone();
  };
  return (
    <View class="absolute inset-0 items-center justify-center" style={{ backgroundColor: "rgba(0,0,0,0.4)" }}>
      <View class="w-[320px] p-4 gap-3 rounded-xl border border-border bg-popover shadow-2xl" role="dialog" accessibilityLabel="Resize the map">
        <Text class="text-sm font-semibold text-foreground">Resize the map</Text>
        <Line label="Columns"><Scrub label="Columns" value={w()} min={1} max={1024} onCommit={(v) => w.set(Math.round(v))} /></Line>
        <Line label="Rows"><Scrub label="Rows" value={h()} min={1} max={1024} onCommit={(v) => h.set(Math.round(v))} /></Line>
        <Text class="text-xs text-muted-foreground">Where the old map goes. What falls outside is lost.</Text>
        <View class="flex-row flex-wrap gap-1 self-center w-[76px]">
          {[0, 1, 2].flatMap((r) => [0, 1, 2].map((c) => (
            <View
              class="w-5 h-5 rounded-sm"
              role="button"
              accessibilityLabel={`Old map at row ${r + 1}, column ${c + 1}`}
              accessibilityState={{ selected: spot() === r * 3 + c }}
              classList={{ "bg-primary": spot() === r * 3 + c, "bg-muted hover:bg-accent": spot() !== r * 3 + c }}
              onPress={() => spot.set(r * 3 + c)}
            />
          )))}
        </View>
        <View class="flex-row justify-end gap-2">
          <Button label="Cancel" onPress={props.onDone} />
          <Button label="Resize" main onPress={done} />
        </View>
      </View>
    </View>
  );
}

/** The properties of the map, with nothing chosen: the map, the view and the tile set. Or of the chosen cell. */
function MapProperties(props: { path: string }) {
  const e = () => editorOf(props.path);
  const cell = computed(() => e()?.pointer ?? null);
  const resizing = signal(false);
  const view = computed(() => e()?.view ?? { kind: "square", size: [64, 32] as [number, number], up: 0 });
  // The engine wants the whole view every time, so a patch is laid over what is there now.
  const setView = (patch: Record<string, unknown>) => { const v = view(); editMap(props.path, { do: "set_view", kind: v.kind, size: v.size, up: v.up, ...patch }); };
  const chosen = computed(() => {
    const c = cell();
    const set = e()?.tiles;
    if (!c || !set) return null;
    return tilesOf(set).find((t) => c.tiles.some((s) => s.tile === t.name)) ?? null;
  });
  return (
    <View accessibilityLabel="Properties" class="w-64 shrink-0 bg-card border-l border-border">
      <Scroll class="flex-1">
        {cell() ? (
          <Section title="Cell" note={`${cell()!.column}, ${cell()!.row}`}>
            <Line label="Height"><Text class="text-sm text-foreground">{String(cell()!.height)}</Text></Line>
            {cell()!.tiles.length ? (
              <Line label="Tiles">
                <View class="flex-1 min-w-0 gap-0.5">
                  {cell()!.tiles.map((t) => <Text class="text-sm text-foreground truncate">{`${t.layer}: ${t.tile}`}</Text>)}
                </View>
              </Line>
            ) : null}
            {chosen() ? chosen()!.columns.map(([k, v]) => <Line label={k}><Text class="flex-1 min-w-0 text-sm text-foreground truncate">{v}</Text></Line>) : null}
          </Section>
        ) : (
          <>
            <Section title="Map" note={`${e()?.size[0] ?? 0} × ${e()?.size[1] ?? 0}`}>
              <Line label="Columns"><Text class="text-sm text-foreground">{String(e()?.size[0] ?? 0)}</Text></Line>
              <Line label="Rows"><Text class="text-sm text-foreground">{String(e()?.size[1] ?? 0)}</Text></Line>
              <Button label="Resize…" onPress={() => resizing.set(true)} />
            </Section>
            <Section title="View" note={view().kind === "iso" ? "Isometric" : "Square"}>
              <Line label="Kind">
                <View class="flex-row gap-1">
                  <Button label="Square" on={view().kind === "square"} onPress={() => setView({ kind: "square" })} />
                  <Button label="Isometric" on={view().kind === "iso"} onPress={() => setView({ kind: "iso" })} />
                </View>
              </Line>
              <Line label="Tile width"><Scrub label="Tile width" value={view().size[0]} min={1} max={4096} onCommit={(v) => setView({ size: [Math.round(v), view().size[1]] })} /></Line>
              <Line label="Tile height"><Scrub label="Tile height" value={view().size[1]} min={1} max={4096} onCommit={(v) => setView({ size: [view().size[0], Math.round(v)] })} /></Line>
              <Line label="Step up"><Scrub label="Step up" value={view().up} min={0} max={1024} onCommit={(v) => setView({ up: v })} /></Line>
              <View class="flex-row flex-wrap gap-1">
                {[[64, 32], [128, 64], [32, 16], [32, 32]].map(([w, h]) => (
                  <Button label={`${w} × ${h}`} on={view().size[0] === w && view().size[1] === h} onPress={() => setView({ size: [w, h] })} />
                ))}
              </View>
            </Section>
            <Section title="Tile set" note={e()?.tiles ?? ""}>
              <Text class="text-sm text-foreground">{e()?.tiles || "None"}</Text>
            </Section>
          </>
        )}
      </Scroll>
      {resizing() ? <ResizeAsk path={props.path} cols={e()?.size[0] ?? 0} rows={e()?.size[1] ?? 0} onDone={() => resizing.set(false)} /> : null}
    </View>
  );
}

/** The banner for a map that was changed outside while this one had work unsaved. Theirs takes the outside version in,
 * Mine saves this one over the file. Both are the engine's reload and overwrite. */
function MapConflict(props: { path: string }) {
  const conflict = computed(() => !!editorOf(props.path)?.conflict);
  return (
    <View class="shrink-0">
      {conflict()
        ? <Conflict what="map" onTheirs={() => editMap(props.path, { do: "reload" })} onMine={() => editMap(props.path, { do: "overwrite" })} />
        : null}
    </View>
  );
}

export function MapPage(props: { path: string }) {
  // The editor is opened once, when the page is built, and read again while it is open.
  untracked(() => openEditor(props.path));
  cleanup(() => closeEditor(props.path));
  return (
    <View class="flex-1 min-h-0">
      <MapConflict path={props.path} />
      <View class="flex-1 min-h-0 flex-row">
        <MapTools path={props.path} />
        <View class="flex-1 min-h-0">
          <Canvas path={props.path} />
          <Legend path={props.path} />
          <Zoom path={props.path} />
        </View>
        {focusMode() ? null : <MapProperties path={props.path} />}
      </View>
      {focusMode() ? null : (
        <View class="h-[208px] shrink-0 flex-row">
          <MapLayers path={props.path} />
          <MapTiles path={props.path} />
        </View>
      )}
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