// A scene's page: the tools, the stage and the timeline.
import { computed, gpuView, pixelRatio, type Point, signal, Text, untracked, View, type ViewRef } from "nsh";
import { CopyMenu } from "./hand-over";
import { Icon } from "./icons";
import { holdingC } from "./notes.ts";
import { Areas, beginArea, endArea, isDrawingArea, stretchArea } from "./notes.tsx";
import { captionsOn, drawingOf, ended, looping, playFrame, playing, revision, run, scene, shown, useScene } from "./studio";
import { setting } from "./settings";
import { focusMode, inFront, nameOf, open, panelTab } from "./tabs";
import { Timeline } from "./timeline";
import { Tools } from "./tools";
import { Button, Conflict } from "./ui";

const Surface = gpuView<{ playing: boolean; loop: boolean; revision: number; ratio: number }, { frame: { frame: number; round: number }; ended: { frame: number } }>("strobe/stage", {
  props: ["playing", "loop", "revision", "ratio"],
  events: ["frame", "ended"],
});

/** The words to show on the current frame. */
const caption = computed(() => {
  const s = scene();
  if (!s || !captionsOn()) return "";
  const now = playing() ? playFrame() : s.frame;
  return s.captions.findLast((c) => c.at <= now)?.text ?? "";
});

let area: ViewRef | undefined;
/** Gives the keys to the stage, so letters pick tools instead of rows in the file tree. */
export const focusStage = () => setTimeout(() => area?.focus(), 30);

function Stage() {
  const conflict = computed(() => !!scene()?.conflict);
  const size = signal({ width: 1, height: 1 });
  /** Properties came forward for this selection already. */
  let told = !!untracked(scene)?.selected;
  const send = (phase: "down" | "move" | "up", at: { x: number; y: number }, shift: boolean) => {
    run({ do: "pointer", phase, x: at.x, y: at.y, w: untracked(size).width, h: untracked(size).height, shift });
    if (phase !== "up") return;
    const some = !!scene()?.selected;
    if (some && !told) panelTab.set("properties");
    told = some;
  };
  const menu = signal<Point | null>(null);
  /** A right press means what is under it, as a press does. */
  const mean = (at: { x: number; y: number }) => {
    const s = scene();
    if (s && inFront() !== s.path) open(s.path);
    if (playing() || s?.tool !== "select") return;
    send("down", at, false);
    send("up", at, false);
  };
  return (
    <View class="flex-1 min-h-0">
      {conflict() ? <Conflict what={drawingOf(scene()?.path ?? "") ?? "scene"} onTheirs={() => run({ do: "reload" })} onMine={() => run({ do: "overwrite" })} /> : null}
      <View ref={(r: ViewRef) => (area = r)} focusable class="flex-1 min-h-0 bg-sidebar">
        <View testID="around" class="absolute left-0 right-0 top-0 bottom-0" style={{ backgroundColor: setting<string>("stage.around"), pointerEvents: "none" }} />
        <Surface
          testID="stage"
          accessibilityLabel="Stage"
          class="flex-1 min-h-0"
          playing={playing()}
          loop={looping()}
          revision={revision()}
          ratio={pixelRatio()}
          onFrame={(e) => shown(e.frame, e.round)}
          onEnded={(e) => ended(e.frame)}
          onLayout={({ bounds }) => size.set(bounds.size)}
          onTouchStart={(e) => (holdingC() && !playing() ? beginArea({ x: e.locationX, y: e.locationY }) : send("down", { x: e.locationX, y: e.locationY }, e.modifiers.shift))}
          // Coming back over the stage with no button held means it was let go outside.
          onMouseMove={(e) => (isDrawingArea() ? (e.pressedButton === "left" ? stretchArea(e.position) : endArea(size())) : scene()?.dragging && send(e.pressedButton === "left" ? "move" : "up", e.position, e.modifiers.shift))}
          onMouseUp={(e) => (isDrawingArea() ? (stretchArea(e.position), endArea(size())) : scene()?.dragging && send("up", e.position, e.modifiers.shift))}
          onContextMenu={(e) => (mean(e.position), menu.set(e.position))}
        />
        <Areas size={size} />
        <CopyMenu at={menu()} onClose={() => (menu.set(null), focusStage())} />
        {caption() ? (
          <View class="absolute left-4 right-4 bottom-4 items-center" style={{ pointerEvents: "none" }}>
            <Text class="px-3 py-1 rounded-md text-xl text-center" style={{ color: "#ffffff", backgroundColor: "rgba(0,0,0,0.75)" }}>{caption()}</Text>
          </View>
        ) : null}
      </View>
    </View>
  );
}

/** The scene in a pane. Only one scene is on the stage, so another one waits here until it is pressed. */
export function ScenePage(props: { path: string }) {
  const mine = computed(() => scene()?.path === props.path);
  return (
    <View class="flex-1 min-h-0">
      {mine() ? (
        <View class="flex-1 min-h-0 flex-row">
          {focusMode() ? null : <Tools />}
          <View class="flex-1 min-w-0">
            <Stage />
            {focusMode() ? null : <Timeline />}
          </View>
        </View>
      ) : (
        <View class="flex-1 items-center justify-center gap-3 bg-sidebar">
          <Icon name="scene" size={36} />
          <Text class="text-sm text-muted-foreground">{`${nameOf(props.path)} waits while another scene is on the stage.`}</Text>
          <Button label="Show it here" onPress={() => useScene(props.path)} />
        </View>
      )}
    </View>
  );
}
