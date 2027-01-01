// Maps: looking at them, their layers and what is shown over them. Run with bin/test Map. src/try-door.tsx reads and writes
// the project's files for the test, as another program would.
import { type App, expect, open, test } from "nsh/test";

const large = { width: 1500, height: 1000 };
const small = { width: 1000, height: 640 };
const shot = (app: App, name: string) => app.screenshot(`.nsh/shots/${name}.png`);
const HILL = "levels/hill.map.yaml";

let tries = 0;
async function tried<T>(app: App, what: object): Promise<T> {
  const key = `tried-${++tries}`;
  await app.host.send("try", { id: tries, ...what });
  await app.waitUntil(() => app.storage()[key] !== undefined, { timeout: 15000 });
  const said = JSON.parse(app.storage()[key]);
  if (said?.failed) throw new Error(said.failed);
  return said;
}
const read = async (app: App, path = HILL) => (await tried<{ text: string }>(app, { read: path })).text;
const write = (app: App, path: string, text: string) => tried(app, { put: path, text });

async function find(app: App, name: string) {
  await app.keyboard.press("mod+k");
  await app.waitFor("label:Find");
  await app.type("label:Find", name);
  await app.wait(300);
  await app.keyboard.press("enter");
  await app.waitFor(`role:tab[${name}]`);
}
async function start(size = large) {
  const app = await open("./src/try-door.tsx", size);
  await app.waitFor("role:tab[game-design.md]");
  await app.wait(1000);
  return app;
}
async function openMap(app: App) {
  await find(app, "hill.map.yaml");
  await app.waitFor("id:map");
  await app.waitUntil(() => zoom(app) > 0, { timeout: 15000 });
  await app.wait(400);
}
const zoom = (app: App) => parseInt(app.accessibility("role:button[Show the whole map]")?.value ?? "0");
const all = (app: App) => app.texts().join("\n");
async function choose(app: App, label: string) {
  await app.press("role:button[Show]");
  await app.waitFor(`role:menuitem[${label}]`);
  await app.press(`role:menuitem[${label}]`);
  await app.waitFor(`role:menuitem[${label}]`, { state: "gone" });
}
/** Its name, with or without the keys. */
const button = (name: string) => `role:button[${name}]`;

test("a map opens as a map, and tells what is under the pointer", async () => {
  const app = await start();
  await openMap(app);
  expect(app.count(button("Show"))).toBe(1);
  expect(all(app)).toContain("8 columns, 5 rows");
  expect(all(app)).toContain("Isometric");
  await shot(app, "map-large");
  // The middle of the view is on the hill.
  await app.hover("id:map");
  await app.waitUntil(() => /Column \d, row \d/.test(all(app)), { timeout: 3000 });
  expect(all(app)).toMatch(/Height [12]/);
  expect(all(app)).toContain("Ground: grass");

  const whole = zoom(app);
  await app.keyboard.press("mod+1");
  await app.waitUntil(() => zoom(app) === 100);
  await app.keyboard.press("mod+plus");
  expect(zoom(app)).toBe(125);
  await app.keyboard.press("0");
  await app.waitUntil(() => zoom(app) === whole);

  // The file as text, and back.
  await app.press(button("Text"));
  await app.waitFor("label:File text");
  expect(app.count("id:map")).toBe(0);
  await app.press(button("Map"));
  await app.waitFor("id:map");
}, 60000);

test("an eye hides a layer, and the view asks for it hidden", async () => {
  const app = await start(small);
  await openMap(app);
  await app.press(button("Hide Things"));
  await app.waitFor(button("Show Things"));
  const state = await tried<EditorState>(app, { mapeditstate: HILL });
  const things = state.layers.find((l: EditorState) => l.id === "things");
  expect(things.hidden).toBe(true);
  await app.wait(300);
  await shot(app, "map-small");
}, 60000);

test("a column and the way from a cell are shown over the map", async () => {
  const app = await start();
  await openMap(app);
  await choose(app, "walk");
  await app.waitUntil(() => app.accessibility(button("Show"))?.value === "walk");
  await app.wait(300);
  await shot(app, "map-walk");
  await choose(app, "cost");
  await app.wait(300);
  await shot(app, "map-cost");

  await choose(app, "From here");
  await app.waitUntil(() => all(app).includes("Press a cell"));
  await app.press("id:map");
  await app.waitUntil(() => /\d+ cells from column \d, row \d/.test(all(app)), { timeout: 3000 });
  await app.wait(300);
  await shot(app, "map-from");
  await app.keyboard.press("escape");
  await app.waitUntil(() => app.count("id:from") === 0);
  expect(app.accessibility(button("Show"))?.value).toBe("nothing");
}, 60000);

test("a change from outside is seen, and the view stays", async () => {
  const app = await start();
  const before = await read(app);
  await openMap(app);
  await app.keyboard.press("mod+plus");
  await app.keyboard.press("mod+plus");
  const was = zoom(app);
  try {
    await app.hover("id:map");
    await app.waitUntil(() => all(app).includes("Ground: grass"));
    await write(app, HILL, before.replace("legend: {g: grass, w: water, r: road}", "legend: {g: road, w: water, r: grass}"));
    await app.waitUntil(() => all(app).includes("Ground: road"), { timeout: 2500 });
    expect(zoom(app)).toBe(was);

    // A mistake is told above the last good map, and the editor's own reload says its line too.
    await write(app, HILL, before.replace("      ....t...\n", "      ....t....\n"));
    await app.waitUntil(() => all(app).includes("Line 27: "), { timeout: 8000 });
    expect(app.count("id:map")).toBe(1);
    await shot(app, "map-mistake");
  } finally {
    await write(app, HILL, before);
  }
  // The view stops telling the mistake once the file is mended; the notice of the editor's reload is dismissed.
  await app.waitUntil(() => !all(app).includes("Go to the line"), { timeout: 3000 });
  if (app.count(button("Dismiss")) > 0) await app.press(button("Dismiss"));
  await app.waitUntil(() => !all(app).includes("Line 27: "), { timeout: 3000 });
}, 60000);

test("a broken map opens as text, with its line", async () => {
  const app = await start(small);
  const before = await read(app);
  await write(app, HILL, before.replace("      ....t...\n", "      ....t....\n"));
  try {
    await find(app, "hill.map.yaml");
    await app.waitFor("label:File text");
    expect(all(app)).toContain("Line 27: ");
    expect(app.count("id:map")).toBe(0);
    await app.wait(300);
    await shot(app, "map-broken");
    await app.press(button("Go to the line"));
    await app.waitUntil(() => all(app).includes("Line 27, column 1"), { timeout: 3000 });
  } finally {
    await write(app, HILL, before);
  }
  // Mended, it can be a map.
  await app.waitUntil(() => !all(app).includes("Line 27: "), { timeout: 3000 });
  await app.press(button("Map"));
  await app.waitFor("id:map");
}, 60000);

type EditorState = Record<string, any>;

/** Opens the editor of the example map, puts the grid on and a tile in hand, and gives the state after them. */
async function editHill(app: App) {
  await tried(app, { mapeditopen: HILL });
  await tried(app, { mapedit: HILL, command: { do: "show", grid: true, overlay: null } });
  return await tried<EditorState>(app, { mapedit: HILL, command: { do: "hold", tile: "grass" } });
}

test("the map editor carries its state, and the view draws its overlays over the map", async () => {
  const app = await start();
  await openMap(app);
  const first = await editHill(app);
  // What 930's state sends, and nothing more: no rows of cells cross the door.
  expect(first.name).toBe("Hill");
  expect(first.size).toEqual([8, 5]);
  expect(first.tool).toBe("pencil");
  expect(first.tile).toBe("grass");
  expect(first.grid).toBe(true);
  expect(first.canUndo).toBe(false);
  expect(first.canRedo).toBe(false);
  expect(first.dirty).toBe(false);
  expect(first.conflict).toBe(false);
  expect(first.layers.map((l: EditorState) => l.id)).toEqual(["things", "ground"]);
  expect(first.layers[0].count).toBeGreaterThan(0);
  expect(JSON.stringify(first).length).toBeLessThan(4000);
  // The pointer over a cell on the hill: the state says that cell and its height, not the cell behind.
  await app.hover("id:map");
  await app.wait(500);
  const pointed = await tried<EditorState>(app, { mapeditstate: HILL });
  expect(pointed.pointer).not.toBeNull();
  expect(typeof pointed.pointer.column).toBe("number");
  expect(typeof pointed.pointer.row).toBe("number");
  expect(typeof pointed.pointer.height).toBe("number");
  expect(pointed.pointer.tiles.length).toBeGreaterThan(0);
  await shot(app, "map-editor");
}, 60000);

test("the map editor's pictures for a person, at two sizes", async () => {
  const big = await start({ width: 1500, height: 920 });
  await openMap(big);
  await editHill(big);
  await big.hover("id:map");
  await big.wait(500);
  await shot(big, "map-editor-large");
  const little = await start({ width: 1000, height: 640 });
  await openMap(little);
  await editHill(little);
  await little.hover("id:map");
  await little.wait(500);
  await shot(little, "map-editor-small");
}, 60000);

/** Water is picked, drawn over three cells, taken back with undo, filled over the grass, saved, and read in the file. */
test("water is picked, drawn, undone, filled, saved and read in the file", async () => {
  const app = await start();
  const before = await read(app);
  try {
  await openMap(app);
  await tried(app, { mapedit: HILL, command: { do: "hold", tile: "water" } });
  await tried(app, { mapedit: HILL, command: { do: "paint", layer: "ground", cells: [[2, 2], [3, 2], [4, 2]], tile: "water" } });
  let state = await tried<EditorState>(app, { mapeditstate: HILL });
  expect(state.tile).toBe("water");
  expect(state.dirty).toBe(true);
  // Undo takes the three cells back, and the map is as it was.
  await tried(app, { mapedit: HILL, command: { do: "undo" } });
  state = await tried<EditorState>(app, { mapeditstate: HILL });
  expect(state.canUndo).toBe(false);
  expect(state.dirty).toBe(false);
  // Fill the grass at column 1, row 1 with water.
  await tried(app, { mapedit: HILL, command: { do: "fill", layer: "ground", at: [1, 1], tile: "water" } });
  state = await tried<EditorState>(app, { mapeditstate: HILL });
  expect(state.dirty).toBe(true);
  // Saved, the file says it: the first ground row is all water now.
  await tried(app, { mapedit: HILL, command: { do: "save" } });
  state = await tried<EditorState>(app, { mapeditstate: HILL });
  expect(state.dirty).toBe(false);
  const text = await read(app);
  expect(text).not.toBe(before);
  expect(text).toContain("wwwwwwww");
  } finally {
    await write(app, HILL, before);
  }
}, 60000);

/** Turned to square in Properties, the rows of the file are the rows they were. */
test("a map turned to square keeps its rows in the file", async () => {
  const app = await start();
  const before = await read(app);
  try {
  await openMap(app);
  await app.press(button("Square"));
  await tried(app, { mapedit: HILL, command: { do: "save" } });
  const after = await read(app);
  expect(after).toContain("kind: square");
  const rowsOf = (text: string) => text.split("\n").filter((l) => /^\s{6}[a-zA-Z.]+\s*$/.test(l)).join("\n");
  expect(rowsOf(after)).toBe(rowsOf(before));
  } finally {
    await write(app, HILL, before);
  }
}, 60000);

/** A number key picks the layer, and a double press on its name renames it in the file. */
test("a layer is picked with its number, and a double press renames it in the file", async () => {
  const app = await start();
  const before = await read(app);
  try {
  await openMap(app);
  // The layers are front first: things, then ground. The 2 key picks the second.
  await app.hover("id:map");
  await app.keyboard.press("2");
  const picked = await tried<EditorState>(app, { mapeditstate: HILL });
  expect(picked.layer).toBe("ground");
  // A double press on the layer's name opens its field; a new name goes into the file.
  await app.press(button("Layer Ground"));
  await app.press(button("Layer Ground"));
  await app.waitFor("label:Layer name");
  await app.clear("label:Layer name");
  await app.type("label:Layer name", "Earth");
  await app.submit("label:Layer name");
  await app.wait(300);
  await tried(app, { mapedit: HILL, command: { do: "save" } });
  expect(await read(app)).toContain("name: Earth");
  } finally {
    await write(app, HILL, before);
  }
}, 60000);

/** A map changed outside while it has work unsaved shows the conflict; Theirs takes the outside in, Mine saves over it. */
test("a map changed outside with work unsaved shows the conflict, and reload and overwrite answer it", async () => {
  const app = await start();
  const before = await read(app);
  try {
  await openMap(app);
  // Work unsaved: paint one cell of water.
  await tried(app, { mapedit: HILL, command: { do: "hold", tile: "water" } });
  await tried(app, { mapedit: HILL, command: { do: "paint", layer: "ground", cells: [[1, 1]], tile: "water" } });
  expect((await tried<EditorState>(app, { mapeditstate: HILL })).dirty).toBe(true);
  // The file changes outside, to a map named differently.
  await write(app, HILL, before.replace("name: Hill", "name: Outside"));
  // Reading the editor again sees the change: with work unsaved, the conflict is set, not a reload.
  const seen = await tried<EditorState>(app, { mapeditstate: HILL });
  expect(seen.conflict).toBe(true);
  expect(seen.dirty).toBe(true);
  // The banner is shown.
  await app.waitUntil(() => all(app).includes("changed outside"), { timeout: 5000 });
  // Theirs takes the outside version in: the map is named as the file says, and the conflict is over.
  await app.press(button("Theirs"));
  await app.waitUntil(() => !all(app).includes("changed outside"), { timeout: 3000 });
  expect((await tried<EditorState>(app, { mapeditstate: HILL })).name).toBe("Outside");
  } finally {
    await write(app, HILL, before);
  }
  // Mine keeps ours: the same setup, then overwrite, and the file says our name.
  const app2 = await start();
  try {
  await openMap(app2);
  await tried(app2, { mapedit: HILL, command: { do: "hold", tile: "water" } });
  await tried(app2, { mapedit: HILL, command: { do: "paint", layer: "ground", cells: [[1, 1]], tile: "water" } });
  await write(app2, HILL, before.replace("name: Hill", "name: Outside"));
  await app2.waitUntil(() => all(app2).includes("changed outside"), { timeout: 5000 });
  await app2.press(button("Mine"));
  await app2.waitUntil(() => !all(app2).includes("changed outside"), { timeout: 3000 });
  expect(await read(app2)).toContain("name: Hill");
  } finally {
    await write(app2, HILL, before);
  }
}, 60000);
