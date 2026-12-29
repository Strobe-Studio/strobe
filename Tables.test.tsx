// Tables in documents: found and changed as text, and drawn, written in and undone in the window. Run with bin/test.
// src/try-door.tsx reads and writes the files.
import { type App, expect, open, test } from "nsh/test";
import { type Change, change, dashesFor, type DocTable, tables, toCsv } from "./src/markdown-tables";

const large = { width: 1500, height: 920 };
const small = { width: 1000, height: 640 };
const shot = (app: App, name: string) => app.screenshot(`.nsh/shots/${name}.png`);

// ---- as text ----

const split = (text: string) => text.split("\n");
const found = (text: string) => tables(split(text));
/** The text after one change of its first table. */
function after(text: string, what: Change) {
  const lines = split(text);
  const t = tables(lines)[0];
  return [...lines.slice(0, t.from), ...change(lines, t, what), ...lines.slice(t.to + 1)].join("\n");
}

test("finds tables", () => {
  const plain = found("Before\n\n| For | Colour |\n|:--|:-:|\n| Sky | #fde7c3 |\n| Ball | **red** |\n\nAfter");
  expect(plain).toEqual([{ from: 2, to: 5, cells: [["For", "Colour"], ["Sky", "#fde7c3"], ["Ball", "**red**"]], align: ["start", "center"] }]);
  expect(found("a | b\n--- | --:\n1 | 2")).toEqual([{ from: 0, to: 2, cells: [["a", "b"], ["1", "2"]], align: ["start", "end"] }]);
  expect(found("| a \\| b | c |\n|---|---|\n| `x\\|y` | \\\\ |")[0].cells).toEqual([["a | b", "c"], ["`x|y`", "\\\\"]]);
  expect(found("| a |\n|---|\n| 1 |\n\n| b |\n|---|").map((t) => [t.from, t.to])).toEqual([[0, 2], [4, 5]]);
  // Too few cells are filled, and too many stay.
  expect(found("| a | b |\n|---|---|\n| 1 |\n| 1 | 2 | 3 |")[0].cells).toEqual([["a", "b", ""], ["1", "", ""], ["1", "2", "3"]]);
  expect(found("| a | |\n|---|---|\n|| x |")[0].cells).toEqual([["a", ""], ["", "x"]]);
});

test("leaves alone what is no table", () => {
  const none = ["```\n| a |\n|---|\n```", "---\nname: a | b\n--- | ---\n---", "| a |\n---\n| b |", "a\n---", "| a | b |\n|---|", "> | a |\n> |---|", "- a | b\n--- | ---", "| a | b |\n| 1 | 2 |"];
  for (const text of none) expect([text, found(text)]).toEqual([text, []]);
  // A code block ends a table.
  expect(found("| a |\n|---|\n| 1 |\n```\n| 2 |\n```")[0].to).toBe(2);
});

test("sets one cell, and nothing beside it", () => {
  const text = "|  a|b   |\n|:-|  --- |\n|1   |   2|  \n|  x  |y|";
  const set = (row: number, column: number, to: string) => split(after(text, { do: "set", row, column, text: to }));
  const same = split(text);
  expect(set(1, 1, "two")).toEqual([same[0], same[1], "|1   |   two|  ", same[3]]);
  expect(set(1, 0, "one")).toEqual([same[0], same[1], "|one |   2|  ", same[3]]);
  expect(set(2, 0, "")).toEqual([same[0], same[1], same[2], "|     |y|"]);
  expect(set(0, 1, "b")).toEqual(same);
  expect(set(2, 1, "p | q\nr")).toEqual([same[0], same[1], same[2], "|  x  |p \\| q r|"]);
  expect(set(2, 1, "back\\")[3]).toBe("|  x  |back\\\\|");
  // Without outer |, and in a cell that the line does not have yet.
  const bare = "a | b\n--- | ---\n1";
  expect(after("a | b\n--- | ---\n1 | 2", { do: "set", row: 1, column: 0, text: "" })).toBe("a | b\n--- | ---\n|  | 2 |");
  expect(found(bare)[0].to).toBe(1);
  expect(after("| a | b |\n|---|---|\n| 1 |", { do: "set", row: 1, column: 1, text: "2" })).toBe("| a | b |\n|---|---|\n| 1 | 2 |");
  expect(after("| a |\n|---|\n| 1 | 2 |", { do: "set", row: 0, column: 1, text: "b" })).toBe("| a | b |\n|---|---|\n| 1 | 2 |");
});

test("adds, removes and aligns", () => {
  const text = "| a  | b |\n|----|---|\n| 1  | 2 |\n| 3  | 4 |";
  expect(after(text, { do: "add_row", at: 1 })).toBe("| a  | b |\n|----|---|\n|    |   |\n| 1  | 2 |\n| 3  | 4 |");
  expect(after(text, { do: "add_row", at: 3 })).toBe(`${text}\n|    |   |`);
  expect(after(text, { do: "add_row", at: 0 })).toBe("|    |   |\n|----|---|\n| a  | b |\n| 1  | 2 |\n| 3  | 4 |");
  expect(after(text, { do: "remove_row", at: 1 })).toBe("| a  | b |\n|----|---|\n| 3  | 4 |");
  expect(after(text, { do: "remove_row", at: 0 })).toBe("| 1  | 2 |\n|----|---|\n| 3  | 4 |");
  expect(after("| a |\n|---|", { do: "remove_row", at: 0 })).toBe("");
  expect(after(text, { do: "add_column", at: 1 })).toBe("| a  |   | b |\n|----|---|---|\n| 1  |   | 2 |\n| 3  |   | 4 |");
  expect(after(text, { do: "add_column", at: 2 })).toBe("| a  | b |   |\n|----|---|---|\n| 1  | 2 |   |\n| 3  | 4 |   |");
  expect(after(text, { do: "remove_column", at: 0 })).toBe("| b |\n|---|\n| 2 |\n| 4 |");
  expect(after("| a |\n|---|\n| 1 |", { do: "remove_column", at: 0 })).toBe("");
  expect(after("a | b\n---|---\n1 | 2", { do: "remove_column", at: 1 })).toBe("| a |\n| --- |\n| 1 |");
  expect(split(after(text, { do: "align", column: 0, to: "center" }))[1]).toBe("|:--:|---|");
  expect(split(after(text, { do: "align", column: 1, to: "end" }))[1]).toBe("|----|--:|");
  expect(split(after("| a |\n|:-:|", { do: "align", column: 0, to: "start" }))[1]).toBe("|---|");
  // Whatever is done, it is still one table with the cells it should have.
  for (const start of [text, "a | b\n--- | ---\n1 | 2\n3 | 4", "|a|b|\n|-|-|\n|1|2|\n|3|4|"])
    for (let at = 0; at <= 2; at++) {
      const wide = found(after(start, { do: "add_column", at }));
      expect(wide.map((t: DocTable) => t.cells)).toEqual([[["a", "b"], ["1", "2"], ["3", "4"]].map((row) => [...row.slice(0, at), "", ...row.slice(at)])]);
      expect(found(after(after(start, { do: "add_column", at }), { do: "remove_column", at }))[0].cells).toEqual([["a", "b"], ["1", "2"], ["3", "4"]]);
    }
  expect(dashesFor("| a | b |")).toBe("|---|---|");
  expect(toCsv(found('| a | b |\n|---|---|\n| 1, 2 | say "x" |')[0])).toBe('a,b\n"1, 2","say ""x"""');
});

// ---- in the window ----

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
const read = async (app: App, path: string) => (await tried(app, { read: path })).text;
/** Saves, and waits until the file says this. */
async function saved(app: App, path: string, text: string) {
  await app.keyboard.press("mod+s");
  let now = "";
  for (let i = 0; i < 40 && now !== text; i++) (await app.wait(50), (now = await read(app, path)));
  expect(now).toBe(text);
}
/** Opens the window with a document of its own in front. */
async function start(path: string, text: string, size: Parameters<typeof open>[1] = large) {
  const app = await open("./src/try-door.tsx", size);
  await app.waitFor("role:tab[game-design.md]");
  await tried(app, { put: path, text });
  await find(app, path.split("/").at(-1)!);
  await app.waitFor("label:Document text");
  await app.wait(400);
  return app;
}
async function find(app: App, name: string) {
  await app.keyboard.press("mod+k");
  await app.waitFor("label:Find");
  await app.type("label:Find", name);
  await app.wait(150);
  await app.keyboard.press("enter");
  await app.waitFor("label:Find", { state: "gone" });
}
const FIELD = "label:Cell text";
const press = async (app: App, cell: string) => (await app.press(`id:cell-0-${cell}`), await app.waitFor(FIELD), await app.wait(100));
const type = async (app: App, text: string) => (await app.clear(FIELD), await app.type(FIELD, text), await app.wait(50));
const key = async (app: App, keys: string) => (await app.keyboard.press(keys), await app.wait(150));
const cells = (app: App) => app.count("role:cell") + app.count("role:columnheader");

const odd = "# Odd\n\n|  Name|Size   |\n|:-|  --- |\n|ball   |   2|  \n|  sun  |3|\n\nThe end.\n";
test("a cell is changed in its line only", async () => {
  const app = await start("docs/odd-table.md", odd);
  expect(cells(app)).toBe(6);
  await shot(app, "table-odd");
  await press(app, "1-1");
  await type(app, "20");
  await shot(app, "table-field");
  await key(app, "enter");
  // The one below is open. Escape takes back what is typed in it.
  await type(app, "nothing");
  await key(app, "escape");
  await app.waitFor(FIELD, { state: "gone" });
  await saved(app, "docs/odd-table.md", odd.replace("|   2|", "|   20|"));
  // The text has the keys again, and takes the step back.
  await key(app, "mod+z");
  await saved(app, "docs/odd-table.md", odd);
  expect(cells(app)).toBe(6);
  // Leaving a cell keeps it.
  await press(app, "2-0");
  await type(app, "moon");
  await press(app, "0-0");
  await saved(app, "docs/odd-table.md", odd.replace("|  sun  |", "|  moon |"));
}, 90000);

const small3 = "Typed\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\nEnd\n";
test("Tab goes on, past the last cell, and each step is undone", async () => {
  const path = "docs/tab-table.md";
  const app = await start(path, small3);
  await press(app, "1-0");
  await type(app, "one");
  await key(app, "tab");
  await type(app, "two");
  await key(app, "tab");
  await app.waitFor("id:cell-0-2-0");
  await type(app, "three");
  await key(app, "tab");
  await key(app, "shift+tab");
  const full = "Typed\n\n| a | b |\n|---|---|\n| one | two |\n| three |   |\n\nEnd\n";
  await saved(app, path, full);
  const steps = [full.replace("| three |   |", "|   |   |"), full.replace("| three |   |\n", ""), small3.replace("| 1 |", "| one |"), small3];
  for (const step of steps) (await key(app, "mod+z"), await saved(app, path, step));
  await key(app, "escape");

  const menu = async (cell: string, label: string) => {
    await app.rightClick(`id:cell-0-${cell}`);
    await app.waitFor(`text:${label}`);
    await app.press(`text:${label}`);
    await app.wait(250);
  };
  const table = (...rows: string[]) => `Typed\n\n${rows.join("\n")}\n\nEnd\n`;
  await menu("1-0", "Row below");
  await saved(app, path, table("| a | b |", "|---|---|", "| 1 | 2 |", "|   |   |"));
  await menu("1-0", "Row above");
  await menu("1-0", "Remove row");
  await menu("2-0", "Remove row");
  await saved(app, path, small3);
  await menu("0-1", "Column left");
  await saved(app, path, table("| a |   | b |", "|---|---|---|", "| 1 |   | 2 |"));
  await menu("0-2", "Column right");
  await menu("0-3", "Remove column");
  await menu("0-1", "Remove column");
  await menu("0-1", "Align right");
  await saved(app, path, table("| a | b |", "|---|--:|", "| 1 | 2 |"));

  // As text, until the cursor leaves it.
  await menu("1-1", "Show as text");
  await app.waitUntil(() => cells(app) === 0, { timeout: 3000 });
  await shot(app, "table-as-text");
  await key(app, "mod+end");
  await app.waitUntil(() => cells(app) === 4, { timeout: 3000 });
}, 120000);

test("the cursor goes over a table, and typing makes one", async () => {
  const path = "docs/over-table.md";
  const app = await start(path, small3);
  await app.type("label:Document text", "");
  await key(app, "mod+home");
  // Down twice is the line below the table: the lines of the table are passed over. Up goes back the same way.
  for (const keys of ["down", "down", "down"]) await key(app, keys);
  await app.type("label:Document text", "X");
  await saved(app, path, small3.replace("End", "XEnd"));
  for (const keys of ["home", "up", "up", "up"]) await key(app, keys);
  await app.type("label:Document text", "Y");
  await saved(app, path, small3.replace("End", "XEnd").replace("Typed", "YTyped"));
  // Sideways too, from the empty line above to the empty line below.
  for (const keys of ["down", "right", "right"]) await key(app, keys);
  await app.type("label:Document text", "Z");
  await saved(app, path, small3.replace("End", "ZXEnd").replace("Typed", "YTyped"));
  expect(cells(app)).toBe(4);

  await key(app, "mod+end");
  await key(app, "enter");
  await app.type("label:Document text", "| Name | Size |");
  await key(app, "enter");
  await key(app, "enter");
  await app.waitFor(FIELD);
  await type(app, "ball");
  await key(app, "enter");
  await app.waitUntil(() => cells(app) === 8, { timeout: 3000 });
  await saved(app, path, `${small3.replace("End", "ZXEnd").replace("Typed", "YTyped")}\n| Name | Size |\n|---|---|\n| ball |   |\n`);
  await shot(app, "table-typed");
}, 90000);

test("tables at the very start and end of a file", async () => {
  const path = "docs/edge-table.md";
  const edge = "| a | b |\n|---|---|\n| 1 | 2 |\n\nMiddle\n\n| c | d |\n|---|---|\n| 3 | 4 |";
  const app = await start(path, edge, small);
  expect(cells(app)).toBe(8);
  await shot(app, "table-edges");
  await press(app, "1-1");
  await type(app, "two");
  await key(app, "escape");
  expect(cells(app)).toBe(8);
  // The cursor in the row that stays beside one shows its text. Away from it, it is a table again.
  await app.press("text:Middle");
  for (const keys of ["down", "down"]) await key(app, keys);
  await app.waitUntil(() => cells(app) === 4, { timeout: 3000 });
  await key(app, "mod+home");
  await app.waitUntil(() => app.count("id:cell-1-0-0") === 1 && app.count("id:cell-0-0-0") === 0, { timeout: 3000 });
  await app.press("text:Middle");
  await app.waitUntil(() => cells(app) === 8, { timeout: 3000 });
  // Delete beside a table does not touch it.
  for (const keys of ["down", "delete"]) await key(app, keys);
  await saved(app, path, edge);
}, 60000);

test("a change from outside shows, and what is typed stays", async () => {
  const path = "docs/outside-table.md";
  const app = await start(path, small3);
  const shows = (text: string) => app.waitUntil(() => app.texts().join("\n").includes(text), { timeout: 8000 });
  await tried(app, { put: path, text: small3.replace("| 1 |", "| changed |") });
  await shows("changed");
  await press(app, "1-1");
  await type(app, "mine");
  // A line above it, and a row before its own.
  const theirs = small3.replace("Typed", "Typed\n\nMore").replace("| 1 | 2 |", "| 0 | 0 |\n| 1 | 2 |");
  await tried(app, { put: path, text: theirs });
  await shows("More");
  await app.wait(300);
  expect(app.count(FIELD)).toBe(1);
  await shot(app, "table-outside");
  await key(app, "enter");
  await saved(app, path, theirs.replace("| 1 | 2 |", "| 1 | mine |"));
}, 90000);

const long = "The ball falls faster and faster, hits the ground, squashes flat for two frames and springs back up, a little lower than before, until it lies still.";
const pictures = `# Tables

Six columns, the last of them long.

| Nr | Name | Kind | Frames | Sound | What happens |
|--:|---|:-:|--:|---|---|
| 1 | **Fall** | clip | 24 | \`fall.wav\` | ${long} |
| 2 | *Squash* | clip | 2 | [thud](https://example.com) | See [[ball]]. |
| 3 | ~~Wait~~ | none | 120 | | ${long} |

A short one:

| For | Colour |
|---|---|
| Sky | #fde7c3 |
| Ball | #ef4444 |

> A quote, to see its edge.

\`\`\`
| code |
|---|
\`\`\`
`;
for (const [size, name] of [[large, "1500"], [small, "1000"]] as const)
  test(`pictures at ${name}`, async () => {
    const app = await start("docs/picture-table.md", pictures, size);
    expect(app.count("role:table")).toBe(2);
    await shot(app, `tables-${name}`);
    // Every row fits into the room that the table has: the text below begins after it.
    const [table, last] = [app.layout("id:table-0")!, app.layout("id:cell-0-3-5")!];
    expect(last.y + last.height <= table.y + table.height).toBe(true);
    await press(app, "1-5");
    await shot(app, `tables-field-${name}`);
  }, 60000);

test("many tables open quickly", async () => {
  const table = (n: number) => `## Table ${n}\n\n| Nr | Name | What happens |\n|--:|---|---|\n${Array.from({ length: 30 }, (_, i) => `| ${i} | Row ${i} of ${n} | It moves **${i * n}** points |`).join("\n")}\n`;
  const app = await start("docs/many-tables.md", Array.from({ length: 40 }, (_, n) => table(n)).join("\n"));
  expect(app.count("role:table") > 0).toBe(true);
  await tried(app, { put: "docs/one-line.md", text: "Only this.\n" });
  await find(app, "one-line.md");
  await app.waitFor("role:tab[one-line.md]");
  // From the press on its tab until it is drawn. The press alone takes a third of a second in a test, so one line is measured too.
  const opens = async (name: string, shows: string) => {
    await app.press("role:tab[game-design.md]");
    await app.wait(400);
    const from = Date.now();
    await app.press(`role:tab[${name}]`);
    await app.waitUntil(() => app.texts().some((t) => t.includes(shows)));
    return Date.now() - from;
  };
  const line = await opens("one-line.md", "Only this.");
  const many = await opens("many-tables.md", "Row 29 of 0");
  console.log(`One line: ${line} ms. 40 tables of 30 rows: ${many} ms.`);
  expect(many - line < 300).toBe(true);
  await shot(app, "tables-many");
}, 60000);
