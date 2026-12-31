// Strobe's window with files and keys of its own, for Play.test.tsx and bin/try-play only: a test can neither
// write files nor call strobe-native. Opened on a copy of the example, it adds a scene that shows one clip twice, and a small
// game with code: a title with a button, a level with a ball and two clips that make mistakes, a scene for the keys, one
// with a sound, one that counts its starts, one with a map whose hero goes where one presses, one where a unit shows where it can go, one with words, and one that is YAML.
import { effect, keymap, untracked } from "nsh";
import { Studio } from "strobe-native";
import "../App";
import { command } from "./commands";
import { endGame, game, look, startGame } from "./game";
import { project, refreshFiles, run, tell } from "./studio";
import { open, openProject, playGame } from "./tabs";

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

/** A square that is there for one frame. */
const square = (name: string, fill: string, more: object = {}) => ({
  strobe: 1, name, size: [100, 100], fps: 24, length: 1, background: "#ffffff",
  layers: [{ id: "layer-1", name, keys: [{ at: 1, shapes: [box("square", 0, 0, 100, 100, { fill })] }] }], ...more,
});
const put = (name: string, x: number, y: number, more: object = {}) => ({ ...box(name.toLowerCase(), x, y, 100, 100, more), kind: "clip", src: `library/${name}.clip.json`, name: name.toLowerCase() });
const clipCode = (name: string, body: string, first = "") => `import { Clip } from "strobe";\n${first}\nexport default class ${name} extends Clip {\n${body}\n}\n`;
const WORDS = "logic/words.ts";
const files: Record<string, string> = {
  "data/guns.csv": 'name,damage,says\nRifle,32,"Loud, and far"\nPistol,18,\n',
  "library/Go.clip.json": JSON.stringify(square("Go", "#22c55e", { labels: [{ at: 1, name: "up" }] })),
  "library/Ball.clip.json": JSON.stringify(square("Ball", "#ef4444")),
  "library/Oops.clip.json": JSON.stringify(square("Oops", "#3b82f6")),
  "library/Loop.clip.json": JSON.stringify(square("Loop", "#a855f7")),
  "scenes/title.scene.json": JSON.stringify(scene("Title", [put("Go", 590, 310, { press: { goto: "level" } })])),
  "scenes/level.scene.json": JSON.stringify(scene("Level", [put("Ball", 100, 100), put("Oops", 100, 300), put("Loop", 100, 500)])),
  "library/Runner.clip.json": JSON.stringify(square("Runner", "#ef4444")),
  "scenes/keyboard.scene.json": JSON.stringify(scene("Keyboard", [put("Runner", 100, 100), put("Go", 590, 310)])),
  "library/Runner.ts": clipCode("Runner", `  began = 0;
  steps = 0;
  still = 0;
  update(dt: number) {
    if (keys.hit("1")) [this.began, this.steps] = [this.x, 0];
    if (keys.down("1")) [this.x, this.steps] = [this.x + 240 * dt, this.steps + 1];
    if (keys.up("1")) [this.began, this.still] = [this.x, (console.log("ran", Math.round(this.x - this.began), "in", this.steps), 30)];
    if (this.still && !--this.still) console.log("then", this.x - this.began);
    if (pointer.hit) console.log("pointer", pointer.x, pointer.y, pointer.on?.name ?? "nothing");
  }`, 'import { keys, pointer } from "strobe";'),
  "library/Hum.clip.json": JSON.stringify(square("Hum", "#f59e0b")),
  "scenes/noisy.scene.json": JSON.stringify(scene("Noisy", [put("Hum", 590, 310)])),
  "library/Hum.ts": clipCode("Hum", '  onPress() {\n    if (this.hum?.playing) this.hum.stop();\n    else this.hum = this.sound("bounce", { loop: true, pan: "place" });\n  }'),
  "scenes/keeper.scene.json": JSON.stringify(scene("Keeper", [put("Ball", 590, 310)])),
  "scenes/keeper.ts": `import { Scene, save } from "strobe";

export default class Keeper extends Scene {
  start() {
    const { level } = save.get("progress", { level: 1 });
    console.log("level", level, save.set("progress", { level: level + 1 }));
  }
}
`,
  // Large letters in the scene, and others in a clip.
  "library/Sign.clip.json": JSON.stringify(square("Sign", "#22c55e", { layers: [{ id: "layer-1", name: "Sign", keys: [{ at: 1, shapes: [
    { ...box("board", 0, 0, 100, 100, { fill: "#22c55e" }) },
    { ...box("word", 0, 0, 100, 100, { fill: "#ef4444" }), kind: "text", text: "I", letters: { size: 90, weight: 900, align: "center", valign: "middle" } },
  ] }] }] })),
  "scenes/words.scene.json": JSON.stringify(scene("Words", [
    { ...box("title", 100, 100, 1080, 200, { fill: "#ef4444" }), kind: "text", text: "Press Play", letters: { size: 160, weight: 900, align: "center" } },
    { ...put("Sign", 440, 300), w: 400, h: 400 },
  ])),
  "scenes/walk.scene.json": JSON.stringify(scene("Walk", [{ ...box("map", 0, 0, 1280, 720, { zoom: 2.5 }), kind: "map", src: "levels/hill.map.yaml", name: "ground" }])),
  "scenes/walk.ts": `import { Scene, pointer } from "strobe";

export default class Walk extends Scene {
  async update() {
    const m = this.ground, hero = m.start;
    const to = pointer.hit && m.toTile(pointer.x, pointer.y);
    if (!to || to.row !== Math.round(hero.row)) return;
    const way = [];
    let col = Math.round(hero.col);
    do way.push([(col += Math.sign(to.col - col)), to.row]); while (col !== to.col);
    hero.onStep = (col, row) => console.log("step", col, row);
    if (await hero.walk(m, way, { speed: 3 })) console.log("there", hero.col, hero.row, hero.facing);
  }
}
`,
  "scenes/turn.scene.json": JSON.stringify(scene("Turn", [{ ...box("map", 0, 0, 1280, 720, { zoom: 2.5 }), kind: "map", src: "levels/hill.map.yaml", name: "ground" }])),
  "scenes/turn.ts": `import { Scene, pointer } from "strobe";

export default class Turn extends Scene {
  area = null;
  start() {
    const m = this.ground, unit = m.add("Hero", { col: 3, row: 3 });
    unit.on("press", () => {
      this.area = m.reach([unit.col, unit.row], { steps: 3 });
      m.mark("walk", this.area.cells, { color: "#3b82f6", alpha: 0.5 });
      console.log("blue", this.area.cells.length);
    });
    m.on("press", async () => {
      const to = m.toTile(pointer.x, pointer.y), way = to && this.area?.way(to.col, to.row);
      m.mark("walk", null);
      if (way && await unit.walk(m, way, { speed: 3 })) console.log("there", unit.col, unit.row);
    });
  }
}
`,
  [WORDS]: 'export const words: string[] = ["saved"];\n',
  "library/Ball.ts": clipCode("Ball", '  jumps = 0;\n  start() { console.log("words:", words.join(" "), globalThis.typed ?? "nothing typed"); }\n  onPress() {\n    this.x += 300;\n    console.log("ball at", this.x);\n  }', 'import { words } from "../logic/words";'),
  "library/Oops.ts": clipCode("Oops", '  speed = 3;\n  onPress() {\n    console.warn("now it comes");\n    this.x += speeed;\n  }'),
  "library/Loop.ts": clipCode("Loop", "  turns = 0;\n  onPress() {\n    while (true) this.turns++;\n  }"),
};

/** A scene and a clip in YAML. */
const written = {
  "scenes/hill.scene.yaml": `# Written by hand
strobe: 1
name: Hill
size: [1280, 720]
fps: 24
length: 24
background: "#dbeafe"
layers:
  - id: ground
    name: Ground
    keys:
      - at: 1
        shapes:
          - { id: hill, kind: ellipse, x: 140, y: 420, w: 1000, h: 600, fill: "#22c55e" }
  - id: things
    name: Things
    keys:
      - at: 1
        tween: smooth
        shapes:
          - { id: sun, kind: clip, name: sun, src: library/Sun.clip.yaml, x: 100, y: 80, w: 200, h: 200 } # in the morning
      - at: 24
        shapes:
          - { id: sun, kind: clip, name: sun, src: library/Sun.clip.yaml, x: 980, y: 80, w: 200, h: 200 }
`,
  "library/Sun.clip.yaml": `strobe: 1
name: Sun
size: [100, 100]
fps: 24
length: 1
layers:
  - id: disc
    name: Disc
    keys:
      - at: 1
        shapes:
          - { id: disc, kind: ellipse, x: 0, y: 0, w: 100, h: 100, fill: "#f59e0b" }
`,
};

let ready = false;
effect(() => {
  const p = project();
  if (!p || ready) return;
  ready = true;
  untracked(() => {
    Studio.write(CLIP, JSON.stringify(clip));
    Studio.write(SCENE, JSON.stringify(scene("Play me", [placed("moving", 440, 150), placed("held", 440, 450, { play: "hold" })])));
    for (const [path, text] of Object.entries({ ...files, ...written })) Studio.write(path, text);
    refreshFiles();
    if (p.root.endsWith("/play-many")) setTimeout(() => void many(), 500);
  });
});

const later = (ms: number) => new Promise<void>((done) => setTimeout(done, ms));
/** Starts and ends the small game again and again. */
async function rounds(n: number) {
  // The game stands still while its tab is not there.
  playGame();
  for (let i = 0; i < n; i++) {
    startGame("scenes/level.scene.json");
    while (game().step < 2) await later(10), look();
  }
  endGame();
}

/** For bin/try-play: a hundred games one after the other, then a thousand clips with code at once. It says how the
 * game does while it goes on. */
async function many() {
  await rounds(20);
  console.log("Rounds: 20");
  await later(1500);
  await rounds(100);
  console.log("Rounds: 120");
  await later(1500);
  Studio.write("library/Dot.ts", clipCode("Dot", "  speed = 20;\n  update(dt: number) {\n    this.x += this.speed * dt;\n    if (this.x > 1200) this.x = 0;\n  }"));
  const clips = Array.from({ length: 1000 }, (_, i) => ({ ...placed(`c${i}`, (i % 40) * 30, Math.floor(i / 40) * 27), w: 80, h: 20 }));
  Studio.write(MANY, JSON.stringify(scene("Many", clips)));
  refreshFiles();
  open(MANY);
  command("game").run();
  setInterval(() => console.log(`The game: ${JSON.stringify(game())}`), 1000);
}

// A change and the game in one go, so nothing is saved yet when it starts.
keymap.bind("mod+shift+1", () => (run({ do: "set_background", color: "#22c55e" }), command("game").run()), { when: "always", overFocused: true });
// The clip is broken when the game starts, and whole again when it has been read.
keymap.bind("mod+shift+3", () => (Studio.write(CLIP, "{"), command("game").run(), setTimeout(() => Studio.write(CLIP, JSON.stringify(clip)), 300)), { when: "always", overFocused: true });
keymap.bind("mod+shift+2", () => (look(), tell(`The game: ${JSON.stringify(game())}`)), { when: "always", overFocused: true });
// Code that no game can start with, and then the same file whole again.
keymap.bind("mod+shift+4", () => (Studio.write(WORDS, 'enum Mood { Calm }\nexport const words: string[] = [];\nnamespace Far { export const away = 1; }\n'), playGame()), { when: "always", overFocused: true });
keymap.bind("mod+shift+6", () => void Studio.write(WORDS, files[WORDS]), { when: "always", overFocused: true });
// A key that is really held, for most of a second: bin/hidden waits for this file.
keymap.bind("mod+shift+7", () => void Studio.write("hold-a-key.txt", ""), { when: "always", overFocused: true });
keymap.bind("mod+shift+5", () => void rounds(100).then(() => tell("A hundred games")), { when: "always", overFocused: true });
// The older project that bin/test puts beside this one. It is opened as from the menu, without the system's dialog.
keymap.bind("mod+shift+8", () => void openProject(`${project()?.root}-old`), { when: "always", overFocused: true });
// The small tactics game that bin/test puts beside this one, for the battle test in Play.test.tsx.
keymap.bind("mod+shift+9", () => void openProject(`${project()?.root}/../small-tactics`), { when: "always", overFocused: true });
