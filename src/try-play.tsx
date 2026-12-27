// Strobe's window with files and keys of its own, for Play.test.tsx and scripts/try-play.sh only: a test can neither
// write files nor call strobe-native. Opened on a copy of the example, it adds a scene that shows one clip twice.
import { effect, keymap, untracked } from "nsh";
import { Studio } from "strobe-native";
import "../App";
import { command } from "./commands";
import { project, refreshFiles, run, tell } from "./studio";
import { open } from "./tabs";

const CLIP = "library/Dot.clip.json";
const SCENE = "scenes/play-me.scene.json";
const MANY = "scenes/play-many.scene.json";

const box = (id: string, x: number, y: number, w: number, h: number, more: object) => ({ id, kind: "rect", x, y, w, h, ...more });
/** Goes across in 24 frames. */
const clip = {
  strobe: 1, name: "Dot", size: [400, 100], fps: 24, length: 24, background: "#ffffff",
  layers: [{ id: "layer-1", name: "Dot", keys: [
    { at: 1, tween: "linear", shapes: [box("dot", 0, 0, 100, 100, { fill: "#ef4444" })] },
    { at: 24, shapes: [box("dot", 300, 0, 100, 100, { fill: "#ef4444" })] },
  ] }],
};
const placed = (id: string, x: number, y: number, more: object = {}) => ({ ...box(id, x, y, 400, 100, more), kind: "clip", src: CLIP });
const scene = (name: string, shapes: object[]) => ({ strobe: 1, name, size: [1280, 720], fps: 24, length: 48, background: "#fde7c3", layers: [{ id: "layer-1", name: "Clips", keys: [{ at: 1, shapes }] }] });

let ready = false;
effect(() => {
  const p = project();
  if (!p || ready) return;
  ready = true;
  untracked(() => {
    Studio.write(CLIP, JSON.stringify(clip));
    Studio.write(SCENE, JSON.stringify(scene("Play me", [placed("moving", 440, 150), placed("held", 440, 450, { play: "hold" })])));
    refreshFiles();
    if (p.root.endsWith("/play-many")) setTimeout(many, 500);
  });
});

/** A thousand clips at once, for scripts/try-play.sh. It says how the game does while it goes on. */
function many() {
  const clips = Array.from({ length: 1000 }, (_, i) => ({ ...placed(`c${i}`, (i % 40) * 30, Math.floor(i / 40) * 27), w: 80, h: 20 }));
  Studio.write(MANY, JSON.stringify(scene("Many", clips)));
  refreshFiles();
  open(MANY);
  command("game").run();
  setInterval(() => console.log(`The game: ${Studio.gameState()}`), 1000);
}

// A change and the game in one go, so nothing is saved yet when it starts.
keymap.bind("mod+shift+1", () => (run({ do: "set_background", color: "#22c55e" }), command("game").run()), { when: "always", overFocused: true });
// The clip is broken when the game starts, and whole again right after.
keymap.bind("mod+shift+3", () => (Studio.write(CLIP, "{"), command("game").run(), Studio.write(CLIP, JSON.stringify(clip))), { when: "always", overFocused: true });
keymap.bind("mod+shift+2", () => tell(`The game: ${Studio.gameState()}`), { when: "always", overFocused: true });
