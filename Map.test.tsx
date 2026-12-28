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
  await app.waitUntil(() => app.storage()[key] !== undefined, { timeout: 10000 });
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
  await app.waitUntil(() => zoom(app) > 0);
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
  await app.keyboard.press("1");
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

test("an eye hides a layer, and the file stays as it was", async () => {
  const app = await start(small);
  const before = await read(app);
  await openMap(app);
  await app.press(button("Hide Things"));
  await app.waitFor(button("Show Things"));
  await app.press(button("Hide Objects"));
  await app.waitFor(button("Show Objects"));
  await app.press(button("Show Heights"));
  await app.waitFor(button("Hide Heights"));
  await app.wait(300);
  await shot(app, "map-small");
  expect(await read(app)).toBe(before);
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
  await app.press(button("Hide Things"));
  await app.keyboard.press("mod+plus");
  await app.keyboard.press("mod+plus");
  const was = zoom(app);
  try {
    await app.hover("id:map");
    await app.waitUntil(() => all(app).includes("Ground: grass"));
    await write(app, HILL, before.replace("legend: {g: grass, w: water, r: road}", "legend: {g: road, w: water, r: grass}"));
    await app.waitUntil(() => all(app).includes("Ground: road"), { timeout: 2500 });
    expect(zoom(app)).toBe(was);
    expect(app.count(button("Show Things"))).toBe(1);

    // A mistake is told above the last good map.
    await write(app, HILL, before.replace("      ....t...\n", "      ....t....\n"));
    await app.waitUntil(() => all(app).includes("Line 27: "), { timeout: 3000 });
    expect(app.count("id:map")).toBe(1);
    await shot(app, "map-mistake");
  } finally {
    await write(app, HILL, before);
  }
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
