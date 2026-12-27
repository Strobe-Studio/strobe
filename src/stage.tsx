// The stage, and the tools that draw on it.
import { computed, gpuView, pixelRatio, Text, View } from "nsh";
import { captionsOn, playFrame, playing, revision, run, scene, shown, togglePlay, type Tool } from "./studio";
import { Button, Conflict } from "./ui";

const Surface = gpuView<{ playing: boolean; revision: number; ratio: number }, { frame: { frame: number } }>("strobe/stage", {
  props: ["playing", "revision", "ratio"],
  events: ["frame"],
});

export const TOOLS: { id: Tool; label: string; key: string }[] = [
  { id: "select", label: "Select", key: "v" },
  { id: "rect", label: "Rectangle", key: "r" },
  { id: "ellipse", label: "Ellipse", key: "o" },
  { id: "line", label: "Line", key: "l" },
  { id: "pencil", label: "Pencil", key: "p" },
];

const hasCaptions = computed(() => !!scene()?.captions.length);
/** The words to show on the current frame. */
const caption = computed(() => {
  const s = scene();
  if (!s || !captionsOn()) return "";
  const now = playing() ? playFrame() : s.frame;
  return s.captions.findLast((c) => c.at <= now)?.text ?? "";
});

export function Toolbar() {
  return (
    <View class="min-h-11 px-3 py-1 flex-row flex-wrap items-center gap-1 border-b border-border">
      {TOOLS.map((t) => (
        <Button label={t.label} hint={`${t.label} (${t.key.toUpperCase()})`} on={scene()?.tool === t.id} onPress={() => run({ do: "tool", tool: t.id })} />
      ))}
      <View class="flex-1" />
      {hasCaptions() ? <Button label="Captions" hint={captionsOn() ? "Hide captions" : "Show captions"} on={captionsOn()} onPress={() => captionsOn.update((on) => !on)} /> : null}
      <Button label="Undo" off={!scene()?.canUndo} onPress={() => run({ do: "undo" })} />
      <Button label="Redo" off={!scene()?.canRedo} onPress={() => run({ do: "redo" })} />
      <Button label={playing() ? "Stop" : "Play"} hint={playing() ? "Stop (Space)" : "Play (Space)"} main onPress={togglePlay} />
    </View>
  );
}

export function Stage() {
  const conflict = computed(() => !!scene()?.conflict);
  let size = { width: 1, height: 1 };
  const send = (phase: "down" | "move" | "up", at: { x: number; y: number }, shift: boolean) =>
    run({ do: "pointer", phase, x: at.x, y: at.y, w: size.width, h: size.height, shift });
  return (
    <View class="flex-1 min-h-0">
      {conflict() ? <Conflict what="scene" onTheirs={() => run({ do: "reload" })} onMine={() => run({ do: "overwrite" })} /> : null}
      <View class="flex-1 min-h-0">
        <Surface
          testID="stage"
          accessibilityLabel="Stage"
          class="flex-1 min-h-0"
          playing={playing()}
          revision={revision()}
          ratio={pixelRatio()}
          onFrame={(e) => shown(e.frame)}
          onLayout={({ bounds }) => (size = bounds.size)}
          onTouchStart={(e) => send("down", { x: e.locationX, y: e.locationY }, e.modifiers.shift)}
          // Coming back over the stage with no button held means it was let go outside.
          onMouseMove={(e) => scene()?.dragging && send(e.pressedButton === "left" ? "move" : "up", e.position, e.modifiers.shift)}
          onMouseUp={(e) => scene()?.dragging && send("up", e.position, e.modifiers.shift)}
        />
        {caption() ? (
          <View class="absolute left-4 right-4 bottom-4 items-center" style={{ pointerEvents: "none" }}>
            <Text class="px-3 py-1 rounded-md text-xl text-center" style={{ color: "#ffffff", backgroundColor: "rgba(0,0,0,0.75)" }}>{caption()}</Text>
          </View>
        ) : null}
      </View>
    </View>
  );
}
