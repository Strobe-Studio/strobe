// Notes on words, frames, an area and a file, and what an agent answers. Run with bin/test, which says where the strobe program
// is. src/try-door.tsx starts programs and reads and writes files, and bin/hidden holds the key C, which needs wtype.
import { type App, expect, open, test } from "nsh/test";

const large = { width: 1500, height: 920 };
const small = { width: 1000, height: 640 };
const SCENE = "scenes/noted.scene.yaml";
const DOC = "docs/flat.md";
const WORDS = "It hits the ground and squashes flat.";
const shot = (app: App, name: string) => app.screenshot(`.nsh/shots/${name}.png`);

const scene = `strobe: 1
name: Noted
size: [1280, 720]
fps: 24
length: 60
layers:
  - id: sky
    name: Sky
    keys:
      - at: 1
        shapes:
          - {id: sun, kind: rect, x: 540, y: 260, w: 200, h: 200, fill: "#ef4444"}
      - at: 40
        shapes: []
`;

// A document of its own: other tests write into those of the example.
const text = `# Flat

A loop.

## The scene

1. The ball hangs in the air.
2. **0.5s** ${WORDS}
3. It springs back.
`;

let tries = 0;
async function tried<T = Record<string, string>>(app: App, what: object): Promise<T> {
  const id = ++tries;
  await app.host.send("try", { id, ...what });
  const key = `tried-${id}`;
  await app.waitUntil(() => app.storage()[key] !== undefined, { timeout: 20000 });
  const said = JSON.parse(app.storage()[key]);
  if (said?.failed) throw new Error(said.failed);
  return said;
}
async function says(app: App, ...args: string[]) {
  const r = await tried<{ code: number; out: string; err: string }>(app, { run: args });
  if (r.code !== 0 || r.err) throw new Error(`${args.join(" ")}: ${r.err || r.out}`);
  return r.out;
}
const read = async (app: App, path: string) => (await tried(app, { read: path })).text;
const rootOf = async (app: App) => JSON.parse(await says(app, "window", "--json")).state.project.folder as string;
type Note = { id: string; path: string; on: { frame?: number; to?: number; layer?: string; area?: number[]; text?: string } | null; state: string; says: { who: string; text: string }[]; picture?: string };

async function start(more: Parameters<typeof open>[1] = large) {
  const app = await open("./src/try-door.tsx", more);
  await app.waitFor("role:tab[game-design.md]");
  for (let i = 0; i < 60 && !(await tried(app, { files: true }))["home/.local/state/strobe/open.yaml"]; i++) await app.wait(50);
  const root = await rootOf(app);
  // What an earlier test left.
  for (const n of await list(app, root)) await tried(app, { remove: [`.strobe/notes/${n.id}.yaml`], in: root });
  await tried(app, { put: SCENE, text: scene });
  await app.waitUntil(() => app.count("label:Notes") === 0, { timeout: 5000 });
  return { app, root, notes: () => list(app, root) };
}
const list = async (app: App, root: string) => JSON.parse(await says(app, "notes", "--state", "all", "--all", "--json", "--project", root)).notes as Note[];

/** The box stands beside what it is about. */
function apart(app: App, what: string) {
  const [a, b] = [app.layout("id:note-box")!, app.layout(what)!];
  const over = Math.min(a.x + a.width, b.x + b.width) > Math.max(a.x, b.x) && Math.min(a.y + a.height, b.y + b.height) > Math.max(a.y, b.y);
  expect(over).toBe(false);
}

/** Selects the marked words in the document: its eighth line, behind the time. */
async function selectWords(app: App) {
  await app.press("role:tab[flat.md]");
  await app.wait(300);
  await app.type("label:Document text", "");
  await app.keyboard.press("mod+home");
  for (let i = 0; i < 7; i++) await app.keyboard.press("down");
  await app.keyboard.press("end");
  for (let i = 0; i < WORDS.length; i++) await app.keyboard.press("shift+left");
  await app.wait(150);
}

for (const [size, name] of [[large, ""], [small, "-small"]] as const) {
  test(`words, from the note to Done${name}`, async () => {
    const { app, root, notes } = await start(size);
    await tried(app, { put: DOC, text });
    await says(app, "window", "open", DOC, "--project", root);
    await app.waitFor("role:tab[flat.md]");
    await selectWords(app);
    await app.keyboard.press("mod+shift+m");
    await app.waitFor("id:note-box");
    await app.wait(400);
    await shot(app, `note-words-new${name}`);
    // The field has the cursor. Escape closes the box and keeps what was typed.
    await app.type("label:What should be different", "Flatter, and hold it");
    await app.keyboard.press("escape");
    await app.waitFor("id:note-box", { state: "gone" });
    await selectWords(app);
    await app.rightClick("label:Document text");
    await app.press("text:Note");
    await app.waitFor("id:note-box");
    await app.wait(400);
    expect(app.value("label:What should be different")).toBe("Flatter, and hold it");
    await app.type("label:What should be different", " one frame longer.");
    await app.press("role:button[Save]");
    await app.waitFor("id:note-box", { state: "gone" });
    await app.waitFor("text:1 note");

    const [n, ...more] = await notes();
    expect([n.path, n.on!.text, n.state, more.length]).toEqual([DOC, WORDS, "open", 0]);
    expect(n.says.map((s) => [s.who, s.text])).toEqual([["you", "Flatter, and hold it one frame longer."]]);
    expect(await says(app, "notes", "--project", root)).toContain(`${n.id}   ${DOC}, line 8: "${WORDS}"`);

    // The list leads to the words.
    await app.press("role:button[Notes]");
    await app.waitFor("id:notes");
    await app.wait(300);
    await shot(app, `note-list${name}`);
    expect(app.count(`text:In ${root}, do my open notes. \`strobe notes\` lists them.`)).toBe(1);
    await app.press("id:note-row");
    await app.waitFor("id:note-box");
    await says(app, "notes", "answer", n.id, "Held for 3 frames. See frames 12 to 15.", "--project", root);
    await app.waitFor("text:Held for 3 frames. See frames 12 to 15.", { timeout: 2000 });
    await app.wait(400);
    await shot(app, `note-words${name}`);

    // Saying more opens it again.
    await app.type("label:Say more", "Even flatter.");
    await app.press("role:button[Save]");
    await app.waitFor("id:note-box", { state: "gone" });
    expect((await notes())[0].state).toBe("open");
    await app.press("role:button[Notes]");
    await app.press("id:note-row");
    await app.waitFor("id:note-box");
    await app.press("role:button[Set this note to done]");
    await app.waitFor("id:note-box", { state: "gone" });
    await app.waitUntil(() => app.count("text:1 note") === 0);
    expect((await notes())[0].state).toBe("done");
    await app.wait(300);
    await shot(app, `note-words-done${name}`);
    expect(await read(app, DOC)).toBe(text);
    await tried(app, { remove: [DOC], in: root });
  }, 120000);

  test(`frames, an area and a file${name}`, async () => {
    const { app, root, notes } = await start(size);
    await says(app, "window", "open", SCENE);
    await app.waitFor("id:stage");
    await says(app, "window", "frame", "13");
    await app.wait(300);

    // Hold C and drag from the middle of the stage. C alone chooses nothing.
    // A press gives the keys to the stage.
    await app.drag("id:stage", { x: 0, y: 0 });
    await says(app, "window", "select");
    await tried(app, { put: "hold-a-key.txt", text: "c" });
    await app.wait(1000);
    await app.drag("id:stage", { x: 120, y: 80 });
    await app.waitFor("id:note-box");
    // Until C is let go. It writes nothing into the field.
    await app.wait(2200);
    expect(app.value("label:What should be different")).toBe("");
    await app.type("label:What should be different", "The sun is too big here.");
    await shot(app, `note-area-new${name}`);
    await app.press("role:button[Save]");
    await app.waitFor("id:note-area");
    const area = (await notes())[0];
    const [x, y, w, h] = area.on!.area!;
    expect([area.on!.frame, Math.abs(x - 640) < 4, Math.abs(y - 360) < 4]).toEqual([13, true, true]);
    expect(Math.abs(w / h - 1.5) < 0.1).toBe(true);
    // The scene did not change, and nothing is selected.
    expect(app.count("text:1 shape selected")).toBe(0);
    await app.press("role:button[Note on an area]");
    await app.waitFor("text:The sun is too big here.");
    await app.wait(500);
    apart(app, "id:note-area");
    await shot(app, `note-area${name}`);
    await app.press("role:button[Close the note]");

    // The picture that an agent gets has the outline, and a render of the frame has none.
    const shown = JSON.parse(await says(app, "notes", "show", area.id, "--json", "--project", root)) as Note;
    const pixel = async (png: string) => (await tried<{ at: number[][] }>(app, { png, at: [[x, y + Math.round(h / 2)]] })).at[0];
    if (shown.picture) {
      expect(await pixel(shown.picture)).toEqual([255, 207, 63]);
      const plain = `${root}/../note-plain.png`;
      await says(app, "render", `${root}/${SCENE}`, plain, "--from", "13");
      expect(await pixel(plain)).toEqual([239, 68, 68]);
    }
    // On another frame it is not there.
    await says(app, "window", "frame", "14");
    await app.waitFor("id:note-area", { state: "gone" });

    // A note on the frame in front, and 7 frames before it.
    await says(app, "window", "frame", "13");
    await app.keyboard.press("mod+shift+m");
    await app.waitFor("id:note-box");
    await app.wait(400);
    await app.type("label:What should be different", "Slower here.");
    await app.press("role:button[Save]");
    await app.waitFor("role:button[Note on frame 13]");
    await app.press("role:button[Note on frame 13]");
    await app.waitFor("id:note-box");
    await app.wait(500);
    apart(app, "id:note-frame");
    await shot(app, `note-frames${name}`);
    await app.press("role:button[Close the note]");
    await says(app, "window", "frame", "4");
    await says(app, "window", "edit", '{"do":"add_frames","count":7}');
    await says(app, "window", "run", "save");
    await app.waitFor("role:button[Note on frame 20]", { timeout: 3000 });
    expect((await notes()).map((n) => n.on!.frame)).toEqual([20, 20]);

    // The whole file, from its menu in Files.
    if (!app.count("label:Files >> text:ball.md")) await app.press("role:tab[Files]");
    await app.rightClick("label:Files >> text:ball.md");
    await app.press("text:Note");
    await app.waitFor("id:note-box");
    await app.wait(400);
    await app.type("label:What should be different", "Say how heavy it is.");
    await shot(app, `note-file-new${name}`);
    await app.press("role:button[Save]");
    await app.waitFor("text:3 notes");
    await app.press("label:Files >> text:ball.md");
    await app.press("id:notes-at-the-top");
    await app.waitFor("text:Say how heavy it is.");
    await app.wait(400);
    apart(app, "id:notes-at-the-top");
    await shot(app, `note-file${name}`);
    await app.press("role:button[Close the note]");

    await app.press("role:button[Notes]");
    await app.waitFor("id:notes");
    await app.wait(300);
    await shot(app, `note-list-more${name}`);
    await says(app, "window", "close", SCENE);
    await tried(app, { remove: [SCENE], in: root });
  }, 120000);
}

test("words that are gone, two at one place, and a file that cannot be read", async () => {
  const { app, root } = await start();
  const doc = "docs/noted.md";
  await tried(app, { put: doc, text: "# Noted\n\nThe ball is blue and very small.\n\nIt rolls.\n" });
  await says(app, "notes", "add", doc, "Red, please.", "--words", "The ball is blue", "--project", root);
  await says(app, "notes", "add", doc, "How small?", "--words", "blue and very small", "--project", root);
  await says(app, "window", "open", doc);
  await app.waitFor("text:2 notes", { timeout: 3000 });
  await app.wait(500);
  await shot(app, "note-two");
  // Two that are not in the text any more stand at the top.
  await tried(app, { put: doc, text: "# Noted\n\nIt rolls.\n" });
  await app.waitFor("id:notes-at-the-top", { timeout: 5000 });
  await app.press("id:notes-at-the-top");
  await app.waitFor("text:1 of 2");
  await app.wait(400);
  await shot(app, "note-gone");
  await app.press("role:button[The next note]");
  await app.waitFor("text:2 of 2");
  expect(app.count("text:How small?")).toBe(1);
  await app.press("role:button[Close the note]");
  await tried(app, { put: ".strobe/notes/zzzz.yaml", text: "strobe: 1\npath: docs/noted.md\nwhat: 1\n" });
  await app.press("id:problems");
  await app.waitFor("text:.strobe/notes/zzzz.yaml:3", { timeout: 15000 });
  expect(app.count("text:2 notes")).toBe(1);
  await tried(app, { remove: [doc, ".strobe/notes/zzzz.yaml"], in: root });
}, 90000);
