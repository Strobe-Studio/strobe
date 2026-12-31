// The Play tab: a scene that runs as a game. src/try-play.tsx adds the scene to the copy of the example.
import { type App, expect, open, test } from "nsh/test";
import { inflateSync } from "zlib";

const large = { width: 1500, height: 920 };
const small = { width: 1000, height: 640 };

/** Small, unless it is only to be looked at: reading a picture takes long. */
async function start(size = small, scene = "play-me") {
  const app = await open("./src/try-play.tsx", size);
  await app.waitFor("role:tab[game-design.md]");
  await app.keyboard.press("mod+k");
  await app.waitFor("label:Find");
  // With its folder, since a map or a level may be called the same.
  await app.type("label:Find", scene.includes(".") ? scene : `scenes/${scene}`);
  await app.wait(150);
  await app.keyboard.press("enter");
  await app.waitFor(`role:tab[${scene}]`);
  return app;
}
const step = (app: App) => Number(/Step (\d+)/.exec(app.accessibility("id:game")?.value ?? "")?.[1] ?? -1);
/** Asks the engine itself how the game is. */
async function state(app: App) {
  await app.keyboard.press("mod+shift+2");
  const said = () => app.texts().find((t) => t.startsWith("The game: "));
  await app.waitUntil(() => !!said());
  const s = JSON.parse(said()!.slice(10)) as { on: boolean; paused: boolean; step: number; trouble: string | null; scene: string; voices: number; error: { path: string; line: number } | null };
  await app.press("role:button[Dismiss]");
  return s;
}

type Picture = { width: number; height: number; at: (x: number, y: number) => number[] };
/** Reads a PNG with 8 bits a channel, as screenshots are, from the top left to this point of a window that is so wide. */
async function read(app: App, png: Uint8Array, to: { x: number; y: number }, window: number): Promise<Picture> {
  const view = new DataView(png.buffer, png.byteOffset, png.byteLength);
  let [width, height, channels] = [0, 0, 4];
  const parts: Uint8Array[] = [];
  for (let at = 8; at < png.length; ) {
    const size = view.getUint32(at);
    const kind = String.fromCharCode(...png.subarray(at + 4, at + 8));
    if (kind === "IHDR") [width, height, channels] = [view.getUint32(at + 8), view.getUint32(at + 12), png[at + 17] === 2 ? 3 : 4];
    if (kind === "IDAT") parts.push(png.subarray(at + 8, at + 8 + size));
    at += size + 12;
  }
  const packed = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
  let end = 0;
  for (const p of parts) (packed.set(p, end), (end += p.length));
  const raw = inflateSync(packed) as Uint8Array;
  const line = width * channels;
  const out = new Uint8Array(line * height);
  const wide = Math.min(width, Math.ceil((to.x * width) / window)) * channels;
  const high = Math.min(height, Math.ceil((to.y * width) / window));
  for (let y = 0; y < high; y++) {
    // One call may not take longer than 2 seconds.
    if (y % 40 === 39) await app.wait(0);
    const from = y * (line + 1) + 1;
    const filter = raw[from - 1];
    const row = y * line;
    out.set(raw.subarray(from, from + wide), row);
    if (filter === 0 || (filter === 2 && !y)) continue;
    for (let i = row, up = row - line; i < row + wide; i++, up++) {
      const a = i - row >= channels ? out[i - channels] : 0;
      const b = y ? out[up] : 0;
      if (filter === 1) out[i] += a;
      else if (filter === 2) out[i] += b;
      else if (filter === 3) out[i] += (a + b) >> 1;
      else {
        const c = y && i - row >= channels ? out[up - channels] : 0;
        const pa = Math.abs(b - c);
        const pb = Math.abs(a - c);
        const pc = Math.abs(a + b - c - c);
        out[i] += pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
      }
    }
  }
  return { width, height, at: (x, y) => [...out.subarray((y * width + x) * channels, (y * width + x) * channels + 3)] };
}
const isRed = ([r, g, b]: number[]) => Math.abs(r - 0xef) < 12 && Math.abs(g - 0x44) < 12 && Math.abs(b - 0x44) < 12;
// The left arm of the Soldier clip, recoloured for the plan: purple, and nowhere else in the scene.
const isArm = ([r, g, b]: number[]) => Math.abs(r - 0x8a) < 26 && Math.abs(g - 0x4a) < 26 && Math.abs(b - 0x9c) < 26;
/** Whether the recoloured arm shows up anywhere near a place of the scene, over a little grid so a frame's offset does not matter. */
function nearArm(look: { at: (x: number, y: number) => number[] }, x: number, y: number) {
  for (let dx = -14; dx <= 14; dx += 4) for (let dy = -16; dy <= 16; dy += 4) if (isArm(look.at(x + dx, y + dy))) return true;
  return false;
}

/** Looks at the game: the colour at a place of the scene, and where the red of a row begins and ends. */
async function look(app: App, png: Uint8Array) {
  const view = app.layout("id:game")!;
  const window = app.layoutTree()[0].frame.width;
  const picture = await read(app, png, { x: view.x + view.width, y: view.y + view.height }, window);
  const sharp = picture.width / window;
  const scale = Math.min(view.width / 1280, view.height / 720);
  const left = view.x + (view.width - 1280 * scale) / 2;
  const top = view.y + (view.height - 720 * scale) / 2;
  const at = (x: number, y: number) => picture.at(Math.round((left + x * scale) * sharp), Math.round((top + y * scale) * sharp));
  const red = (y: number) => {
    const xs = Array.from({ length: 640 }, (_, i) => i * 2).filter((x) => isRed(at(x, y)));
    return [xs[0] ?? -1, xs.at(-1) ?? -1];
  };
  return { at, moving: red(200), held: red(500) };
}

test("the game runs in a tab: clips move by their own clocks", async () => {
  const app = await start();
  await app.keyboard.press("mod+enter");
  await app.waitFor("role:tab[Play]");
  await app.waitUntil(() => step(app) > 5);
  const early = step(app);
  await app.waitUntil(() => step(app) > early + 5);
  const one = await look(app, await app.screenshot(".nsh/shots/play-small.png"));
  expect(one.moving[0]).toBeGreaterThan(400);
  // The clip takes a second and a picture up to two, so a picture can show it in the same place again, whole rounds
  // later. The waits differ, so that this does not happen every time.
  let moved = 0;
  for (let i = 0; i < 5 && moved <= 8; i++) {
    await app.wait(150 + i * 170);
    const other = await look(app, await app.screenshot());
    expect(other.moving[0]).toBeGreaterThan(400);
    expect(other.held).toEqual(one.held);
    moved = Math.abs(one.moving[0] - other.moving[0]);
  }
  expect(moved).toBeGreaterThan(8);
  // It stands on its first frame.
  expect(Math.abs(one.held[0] - 440)).toBeLessThan(6);
  // The same button ends it.
  expect(app.count("role:button[Stop (Ctrl+Enter)]")).toBe(1);
  expect(app.count("role:button[Dismiss]")).toBe(0);

  // Pause, one step, go on, start again.
  await app.press("role:button[Pause]");
  await app.waitFor("role:button[Go on]");
  const still = step(app);
  const held = await app.screenshot(".nsh/shots/play-paused.png");
  await app.wait(400);
  expect(step(app)).toBe(still);
  const later = await app.screenshot();
  expect(later.length === held.length && later.every((b, i) => b === held[i])).toBe(true);
  await app.press("role:button[One step]");
  await app.wait(200);
  expect(step(app)).toBe(still + 1);
  expect((await state(app)).step).toBe(still + 1);
  await app.press("role:button[Go on]");
  await app.waitUntil(() => step(app) > still + 60);
  const late = step(app);
  await app.press("role:button[Start again]");
  await app.waitUntil(() => step(app) < late && step(app) > 0);

  // Another tab in front: it stands. Back again, it goes on.
  await app.press("role:tab[game-design.md]");
  await app.wait(200);
  const away = await state(app);
  expect([away.on, away.paused]).toEqual([true, true]);
  await app.wait(400);
  expect((await state(app)).step).toBe(away.step);
  await app.press("role:tab[Play]");
  await app.waitUntil(() => step(app) > away.step + 5);

  // Back in the scene, the game has ended.
  await app.keyboard.press("mod+enter");
  await app.waitFor("role:tab[Play]", { state: "gone" });
  expect(app.accessibility("role:tab[play-me]")?.selected).toBe(true);
  expect((await state(app)).on).toBe(false);

  // Space is still the timeline on the stage.
  await app.waitFor("text:Frame 1 of 48");
  await app.keyboard.press("space");
  await app.waitFor("role:button[Stop the scene (Space)]");
  await app.wait(300);
  expect(app.count("text:Frame 1 of 48")).toBe(0);
  await app.keyboard.press("space");
  await app.waitFor("role:button[Play the scene (Space)]");
  expect(app.count("role:tab[Play]")).toBe(0);
  expect((await state(app)).on).toBe(false);
}, 90000);

test("words are seen in a scene and in a clip", async () => {
  const app = await start(small, "words");
  await app.wait(300);
  await app.screenshot(".nsh/shots/words-stage.png");
  await app.keyboard.press("mod+enter");
  await app.waitFor("role:tab[Play]");
  await app.waitUntil(() => step(app) > 5);
  const { at, moving, held } = await look(app, await app.screenshot(".nsh/shots/words-play.png"));
  // The title stands in the middle, and is letters: red and not red take turns.
  expect(moving[0]).toBeGreaterThan(150);
  expect(moving[1]).toBeGreaterThan(900);
  expect(Math.abs((moving[0] + moving[1]) / 2 - 640)).toBeLessThan(25);
  const row = Array.from({ length: 320 }, (_, i) => isRed(at(i * 4, 200)));
  expect(row.filter((red, i) => red && !row[i - 1]).length).toBeGreaterThan(6);
  // The clip's letter is in the middle of its board.
  expect(held[0]).toBeGreaterThan(500);
  expect(held[1]).toBeLessThan(780);
  expect(isRed(at(640, 500))).toBe(true);
  expect(isRed(at(480, 500))).toBe(false);
  expect(app.count("role:button[Dismiss]")).toBe(0);
}, 60000);

test("it starts beside the scene, from the menu, with what is not saved yet", async () => {
  const app = await start();
  await app.keyboard.press("mod+\\");
  await app.waitFor("role:tablist[Tabs at the right]");
  await app.press("role:button[Play (Ctrl+Enter)]");
  await app.waitFor("role:tab[Play]");
  // Both can be seen.
  expect(app.count("id:stage")).toBe(1);
  await app.waitUntil(() => step(app) > 60);
  expect(isRed((await look(app, await app.screenshot(".nsh/shots/play-beside.png"))).at(460, 500))).toBe(true);
  // From the scene, with a new background: the same tab starts anew.
  await app.press("role:tab[play-me]");
  const before = step(app);
  await app.keyboard.press("mod+shift+1");
  await app.waitUntil(() => step(app) >= 0 && step(app) < before);
  await app.wait(300);
  expect(app.count("role:tab[Play]")).toBe(1);
  const [r, g, b] = (await look(app, await app.screenshot())).at(100, 650);
  expect(Math.abs(r - 0x22) + Math.abs(g - 0xc5) + Math.abs(b - 0x5e)).toBeLessThan(20);
  // A broken clip is told with its path. Mended, it is there after Start again.
  await app.press("role:tab[play-me]");
  await app.keyboard.press("mod+shift+3");
  await app.waitUntil(() => app.texts().some((t) => t.startsWith("library/Dot.clip.json")));
  await app.screenshot(".nsh/shots/play-trouble.png");
  await app.press("role:alert >> role:button[Start again]");
  await app.waitFor("role:alert", { state: "gone" });
  expect((await state(app)).trouble).toBe(null);
  // Closing the tab ends it.
  await app.press("role:button[Close Play]");
  await app.waitFor("role:tab[Play]", { state: "gone" });
  expect((await state(app)).on).toBe(false);
}, 90000);

test("it fits a large window, and closing the window ends it", async () => {
  const app = await start(large);
  await app.keyboard.press("mod+enter");
  await app.waitUntil(() => step(app) > 20);
  await app.screenshot(".nsh/shots/play.png");
  // The program ends. Its exit code cannot be read here: bin/try-play reads that of the built one.
  await expect(app.window("main").pressClose()).rejects.toThrow("the host left");
}, 60000);

/** Presses the game at a place of its scene, which is 1280 by 720. */
async function pressAt(app: App, x: number, y: number) {
  const view = app.layout("id:game")!;
  const scale = Math.min(view.width / 1280, view.height / 720);
  await app.press("id:game", { position: { x: (view.width - 1280 * scale) / 2 + x * scale, y: (view.height - 720 * scale) / 2 + y * scale } });
}
const reads = (app: App, text: string) => app.waitUntil(() => app.texts().some((t) => t.includes(text)));
async function startGame(size = small) {
  const app = await start(size, "level");
  await app.keyboard.press("mod+enter");
  await app.waitUntil(() => step(app) > 2);
  return app;
}

for (const size of [large, small]) {
  const wide = String(size.width);
  test(`buttons and code react to presses at ${wide}`, async () => {
    const app = await start(size, "title");
    await app.keyboard.press("mod+enter");
    await app.waitUntil(() => step(app) > 2);
    // Folded, for the title writes nothing.
    expect(app.count("id:console")).toBe(0);
    await pressAt(app, 540, 260);
    await app.wait(200);
    expect(app.texts()).toContain("title");
    await pressAt(app, 640, 360);
    await reads(app, "words: saved nothing typed");
    expect((await state(app)).scene).toBe("scenes/level.scene.json");
    await app.waitFor("text:level");
    // The console has taken some of the room.
    await app.wait(200);
    await pressAt(app, 150, 150);
    await reads(app, "ball at 450");
    // It has gone from there.
    await pressAt(app, 150, 150);
    await app.wait(200);
    expect(app.texts().filter((t) => t.startsWith("ball at"))).toEqual(["ball at 450"]);
    await pressAt(app, 410, 110);
    await reads(app, "ball at 750");
    await app.screenshot(`.nsh/shots/play-code-${wide}.png`);

    // A mistake.
    await pressAt(app, 150, 350);
    await app.waitFor("role:alert");
    expect(app.texts()).toContain("library/Oops.ts:7");
    expect(app.texts()).toContain("speeed is not defined");
    expect(app.texts()).toContain("this.x += speeed;");
    await app.screenshot(`.nsh/shots/play-mistake-${wide}.png`);
    // One size is enough for the rest.
    if (size === large) return;
    const still = (await state(app)).step;
    await app.wait(200);
    expect((await state(app)).step).toBe(still);
    await app.press("role:alert >> role:button[Go on]");
    await app.waitFor("role:alert", { state: "gone" });
    await app.waitUntil(() => step(app) > still + 5);
    // The same place is quiet from then on, and the rest goes on.
    await pressAt(app, 150, 350);
    await reads(app, "2 times");
    await pressAt(app, 750, 150);
    await reads(app, "ball at 1050");
    expect(app.count("role:alert")).toBe(0);
    await app.press("role:button[Console]");
    await app.waitFor("id:console", { state: "gone" });
    await app.press("role:button[Console]");
    await app.press("role:button[Clear the console]");
    await app.waitFor("id:console", { state: "gone" });
  }, 90000);
}

test("Open leads to the line of a mistake", async () => {
  const app = await startGame();
  await pressAt(app, 150, 350);
  await app.waitFor("role:alert");
  await app.press("role:alert >> role:button[Open]");
  await app.waitFor("role:tab[Oops.ts]");
  await reads(app, "Line 7, column 15");
  await app.screenshot(".nsh/shots/play-open.png");
  // So does a place in the console.
  await app.press("role:tab[Play]");
  await app.press("role:button[Open library/Ball.ts:5]");
  await app.waitFor("role:tab[Ball.ts]");
  await reads(app, "Line 5, ");
}, 60000);

test("code that never ends is stopped, and the tab stays alive", async () => {
  const app = await startGame();
  await pressAt(app, 150, 550);
  await app.press("role:button[Console]");
  await app.waitFor("id:console", { state: "gone" });
  expect(app.count("role:alert")).toBe(0);
  await app.waitFor("role:alert");
  // The engine says the line of the loop or that of its method.
  expect(app.texts().some((t) => /^library\/Loop\.ts:[56]$/.test(t))).toBe(true);
  await reads(app, "took longer than 2 seconds");
  await app.press("role:alert >> role:button[Start again]");
  await app.waitFor("role:alert", { state: "gone" });
  await app.waitUntil(() => step(app) > 5);
  // Nobody has to wait for it.
  await pressAt(app, 150, 550);
  await app.press("role:button[Close Play]");
  await app.waitFor("role:tab[Play]", { state: "gone" });
  expect((await state(app)).on).toBe(false);
}, 60000);

test("what is typed and not saved is what runs, and wrong code is told before", async () => {
  const app = await start(small, "words.ts");
  await app.wait(300);
  // The last scene was none, so the first one would play.
  await app.keyboard.press("mod+k");
  await app.type("label:Find", "scenes/level");
  await app.wait(150);
  await app.keyboard.press("enter");
  await app.waitFor("role:tab[level]");
  await app.press("role:tab[words.ts]");
  await app.wait(300);
  await app.type("label:File text", "globalThis.typed = 1; ");
  await app.keyboard.press("mod+enter");
  await reads(app, "words: saved 1");

  await app.keyboard.press("mod+shift+4");
  await reads(app, "The game cannot start yet.");
  expect(app.texts()).toContain("logic/words.ts:1");
  expect(app.texts()).toContain("logic/words.ts:3");
  await app.screenshot(".nsh/shots/play-wrong.png");
  await app.press("role:button[Open logic/words.ts:3]");
  await app.waitFor("role:tab[words.ts]");
  await reads(app, "Line 3, column ");
  await app.keyboard.press("mod+shift+6");
  // The open text follows.
  await reads(app, "saved");
  await app.press("role:tab[Play]");
  await app.press("role:button[Start again]");
  await reads(app, "words: saved nothing typed");
  expect(app.count("role:alert")).toBe(0);
}, 60000);

test("a hundred games one after the other", async () => {
  const app = await start(small, "level");
  await app.keyboard.press("mod+shift+5");
  await app.waitFor("text:A hundred games", { timeout: 40000 });
  expect((await state(app)).on).toBe(false);
  await app.press("role:button[Start again]");
  await app.waitUntil(() => step(app) > 5);
  await reads(app, "words: saved nothing typed");
}, 60000);

test("plain keys belong to the game while it has them", async () => {
  const app = await startGame();
  // Escape would leave this, and Space would play the timeline.
  await app.keyboard.press("mod+.");
  await app.waitFor("role:tab[Play]", { state: "gone" });
  await app.keyboard.press("escape");
  await app.keyboard.press("space");
  await app.wait(300);
  expect(app.count("role:tab[Play]")).toBe(0);
  await app.keyboard.press("mod+.");
  await app.waitFor("role:tab[Play]");
  // A press beside the game takes them away.
  await app.press("role:button[Console]");
  await app.keyboard.press("mod+.");
  await app.waitFor("role:tab[Play]", { state: "gone" });
  await app.keyboard.press("escape");
  await app.waitFor("role:tab[Play]");
}, 60000);

const said = (app: App, start: string) => app.texts().filter((t) => t.startsWith(start));
for (const size of [large, small]) {
  test(`code sees the pointer where it is at ${size.width}`, async () => {
    const app = await start(size, "keyboard");
    await app.keyboard.press("mod+enter");
    await app.waitUntil(() => step(app) > 2);
    // The first one unfolds the console, which takes some of the room.
    for (const [x, y] of [[300, 600], [900, 200], [1270, 10], [15, 700]]) {
      const before = said(app, "pointer ").length;
      await pressAt(app, x, y);
      await app.waitUntil(() => said(app, "pointer ").length > before);
      const [, px, py, on] = said(app, "pointer ").at(-1)!.split(" ");
      expect(Math.abs(Number(px) - x)).toBeLessThan(1);
      expect(Math.abs(Number(py) - y)).toBeLessThan(1);
      expect(on).toBe("nothing");
      await app.wait(200);
    }
    await pressAt(app, 640, 360);
    await app.waitUntil(() => said(app, "pointer ").at(-1)!.endsWith(" go"));
    await app.screenshot(`.nsh/shots/play-pointer-${size.width}.png`);
  }, 60000);
}

for (const size of [large, small]) {
  test(`a hero goes over a map to the tile that is pressed at ${size.width}`, async () => {
    const app = await start(size, "walk");
    await app.keyboard.press("mod+enter");
    await app.waitUntil(() => step(app) > 2);
    // The tile in column 3, row 2, two from the hero.
    await pressAt(app, 580, 300);
    await reads(app, "there 3 2");
    expect(said(app, "step ")).toEqual(["step 2 2", "step 3 2"]);
    expect(said(app, "there ")).toEqual(["there 3 2 east"]);
    expect(app.count("role:alert")).toBe(0);
    await app.wait(200);
    await app.screenshot(`.nsh/shots/play-map-${size.width}.png`);
  }, 60000);
}

for (const size of [large, small]) {
  test(`a unit shows in blue where it can go, and walks there at ${size.width}`, async () => {
    const app = await start(size, "turn");
    await app.keyboard.press("mod+enter");
    await app.waitUntil(() => step(app) > 2);
    // The unit in column 3, row 3.
    await pressAt(app, 520, 290);
    await reads(app, "blue 18");
    await app.wait(200);
    await app.screenshot(`.nsh/shots/play-reach-${size.width}.png`);
    // The tile in column 4, row 4.
    await pressAt(app, 520, 460);
    await reads(app, "there 4 4");
    expect(app.count("role:alert")).toBe(0);
    await app.wait(200);
    await app.screenshot(`.nsh/shots/play-reach-there-${size.width}.png`);
  }, 60000);
}

test("a key that is held moves the ball, and no longer", async () => {
  const app = await start(small, "keyboard");
  await app.keyboard.press("mod+enter");
  await app.waitUntil(() => step(app) > 2);
  await app.keyboard.press("mod+shift+7");
  // The key comes from outside, as from a keyboard. Nothing comes without sway and wtype, or with STROBE_SHOW.
  await app.waitUntil(() => said(app, "then ").length > 0, { timeout: 15000 });
  const [, far, , steps] = said(app, "ran ")[0].split(" ").map(Number);
  expect(steps).toBeGreaterThan(20);
  expect(far).toBe(steps * 4);
  expect(said(app, "then ")).toEqual(["then 0"]);
  await app.screenshot(".nsh/shots/play-key.png");
}, 60000);

for (const size of [large, small]) {
  test(`a sound goes round until it is stopped, and none is left after the tab at ${size.width}`, async () => {
    const app = await start(size, "noisy");
    await app.keyboard.press("mod+enter");
    await app.waitUntil(() => step(app) > 2);
    // Asking takes seconds, so it is asked only where it says something new.
    const voices = async (n: number) => {
      let now = await state(app);
      for (let i = 0; i < 5 && now.voices !== n; i++) now = await state(app);
      expect(now.voices).toBe(n);
      return now;
    };
    await app.press("role:button[Sound off]");
    await app.waitFor("role:button[Sound on]");
    await app.screenshot(`.nsh/shots/play-sound-off-${size.width}.png`);
    await app.press("role:button[Sound on]");
    await app.waitFor("role:button[Sound off]");
    await app.screenshot(`.nsh/shots/play-sound-${size.width}.png`);
    await pressAt(app, 640, 360);
    // Longer than the sound itself.
    await app.wait(1000);
    await voices(1);
    if (size === small) {
      await pressAt(app, 640, 360);
      await voices(0);
      await pressAt(app, 640, 360);
      await voices(1);
    }
    await app.press("role:button[Close Play]");
    await app.waitFor("role:tab[Play]", { state: "gone" });
    expect((await voices(0)).on).toBe(false);
  }, 90000);
}

test("an older project is changed over, says so and shows its name", async () => {
  const app = await start(large);
  await app.keyboard.press("mod+shift+8");
  await app.waitFor("text:strobe.json is now strobe.yaml.");
  await app.waitFor("text:An older film");
  await app.wait(500);
  await app.screenshot(".nsh/shots/changed-over.png");
  await app.press("role:button[Dismiss]");
}, 60000);

test("a CSV is shown as a table, and as text when asked", async () => {
  const app = await start(large, "guns.csv");
  await app.waitFor("id:table");
  await app.waitFor("text:Loud, and far");
  await app.screenshot(".nsh/shots/table.png");
  await app.press("role:button[Text]");
  await app.waitFor("label:File text");
  await app.type("label:File text", "a");
  await app.press("role:button[Table]");
  await app.waitFor("text:aname");
}, 60000);

test("what a game saves is there the next time, until it is forgotten", async () => {
  const app = await start(small, "keeper");
  await app.keyboard.press("mod+enter");
  await reads(app, "level 1 true");
  await app.keyboard.press("mod+enter");
  await app.waitFor("role:tab[Play]", { state: "gone" });
  await app.keyboard.press("mod+enter");
  await reads(app, "level 2 true");
  await app.press("role:button[More]");
  await app.waitFor("role:menuitem[Forget saved values]");
  expect(app.accessibility("role:menuitem[Forget saved values]")?.disabled).toBeFalsy();
  await app.wait(200);
  await app.screenshot(".nsh/shots/play-saves.png");
  await app.press("role:menuitem[Forget saved values]");
  await app.waitFor("role:menuitem[Forget saved values]", { state: "gone" });
  // The game goes on, and there is nothing more to forget.
  const now = step(app);
  await app.waitUntil(() => step(app) > now + 5);
  await app.press("role:button[More]");
  await app.waitFor("role:menuitem[Forget saved values]");
  expect(app.accessibility("role:menuitem[Forget saved values]")?.disabled).toBe(true);
  await app.wait(200);
  await app.screenshot(".nsh/shots/play-saves-none.png");
  await app.keyboard.press("escape");
  await app.waitFor("role:menuitem[Forget saved values]", { state: "gone" });
  await app.press("role:button[Start again]");
  await reads(app, "level 1 true");
}, 60000);

test("an empty scene says that it is empty", async () => {
  const app = await start(small);
  await app.press("role:button[New file]");
  await app.press("role:menuitem[New scene]");
  await app.type("id:new-name", "Nothing");
  await app.keyboard.press("enter");
  await app.waitFor("role:tab[nothing]");
  await app.press("role:button[Play (Ctrl+Enter)]");
  await app.waitFor("text:nothing is still empty.");
  await app.screenshot(".nsh/shots/play-empty.png");
}, 60000);

// The small tactics game, pressed with a real pointer: a soldier, a tile and an enemy. The pictures are saved
// for a person to look at; this test does not judge them by eye, it asserts what the game's own words say.
test("a small tactics battle is pressed and played", async () => {
  const app = await open("./src/try-play.tsx", large);
  await app.waitFor("role:tab[game-design.md]");
  // The small tactics game that bin/test puts beside this one, opened as from the menu, without the system's dialog.
  await app.keyboard.press("mod+shift+9");
  await app.waitFor("role:tab[battle-live]", { timeout: 30_000 });
  // Play the battle.
  await app.keyboard.press("mod+enter");
  await app.waitUntil(() => step(app) > 2);
  const first = await state(app);
  expect([first.scene, first.trouble]).toEqual(["scenes/battle-live.scene.yaml", null]);

  // Press a soldier: it is chosen, and blue tiles show where it may go.
  await pressAt(app, 408, 316); // the body of ally-1
  await reads(app, "chose ally-1");
  const soldierShot = await app.screenshot(".nsh/shots/tactics-soldier.png");
  // The left arm of the clip is recoloured purple; the picture shows it where the arm stands, at its first tile.
  expect(nearArm(await look(app, soldierShot), 400, 315)).toBe(true);

  // Press a tile one step from it: the soldier walks there.
  await pressAt(app, 448, 392); // the tile one step east of ally-1
  await reads(app, "walked ally-1");
  await app.wait(1200); // let the walk finish, so the soldier stands on its new tile
  const tileShot = await app.screenshot(".nsh/shots/tactics-tile.png");
  // The recoloured arm shows up again, one tile further on.
  expect(nearArm(await look(app, tileShot), 432, 331)).toBe(true);

  // Press an enemy: the chosen one turns to it. It is out of range at the start, so nothing is shot yet.
  await pressAt(app, 800, 252); // the body of enemy-1
  await app.wait(300);
  await app.screenshot(".nsh/shots/tactics-enemy.png");

  // The game went on without trouble.
  const last = await state(app);
  expect([last.scene, last.trouble, last.error]).toEqual(["scenes/battle-live.scene.yaml", null, null]);
}, 120_000);

// The last one: every start writes the files afresh, and bin/test looks at what this one saved.
test("a YAML scene is shown, changed, saved and played", async () => {
  const app = await start(large, "hill");
  await app.wait(500);
  await app.screenshot(".nsh/shots/yaml.png");
  expect(app.count("role:button[Dismiss]")).toBe(0);
  await app.press("role:button[Rectangle (R)]");
  await app.drag("id:stage", { x: 90, y: 70 });
  await app.waitFor("Selected shape");
  // It saves itself a moment later.
  await app.wait(1500);
  await app.screenshot(".nsh/shots/yaml-changed.png");
  expect(app.count("role:button[Dismiss]")).toBe(0);
  await app.keyboard.press("mod+enter");
  await app.waitUntil(() => step(app) > 5);
  const s = await state(app);
  expect([s.scene, s.trouble, s.error]).toEqual(["scenes/hill.scene.yaml", null, null]);
  await app.screenshot(".nsh/shots/yaml-game.png");
}, 60000);
