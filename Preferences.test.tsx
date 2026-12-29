// The Preferences page and shortcuts that are changed. Run with bin/test, which gives each start of the app a state folder of
// its own. src/try-preferences.tsx reads and writes the files in it.
import { type App, expect, open, test } from "nsh/test";

const large = { width: 1500, height: 920 };
const small = { width: 1000, height: 640 };
const shot = (app: App, name: string) => app.screenshot(`.nsh/shots/${name}.png`);
const MINE = "config/preferences.yaml";
const SHORTCUTS = "config/shortcuts.yaml";
const LAYOUTS = "config/layouts.yaml";
const WIDTH = "How wide the line of new shapes is.";

async function start(more: Parameters<typeof open>[1] = large) {
  const app = await open("./src/try-preferences.tsx", more);
  await app.waitFor("role:tab[game-design.md]");
  return app;
}
/** Opens the page at one of its parts. */
async function page(app: App, part?: string) {
  await app.keyboard.press("mod+,");
  await app.waitFor("id:find-setting");
  if (part) await app.press(`role:button[${part}]`);
  await app.wait(200);
}
/** Has the app write one of the files in src/try-preferences.tsx. */
const write = (app: App, which: number) => app.keyboard.press(`mod+shift+${which}`);
const file = (app: App, name: string) => (JSON.parse(app.storage().files ?? "{}") as Record<string, string>)[name] ?? "";
const until = (app: App, is: () => boolean) => app.waitUntil(is, { timeout: 5000 });
const chosen = (app: App, tab: string) => app.accessibility(`role:tab[${tab}]`)?.selected === true;
const value = (app: App, button: string) => app.accessibility(`role:button[${button}]`)?.value;
const all = (app: App) => app.texts().join("\n");
/** Types a number over the one that shows. */
async function type(app: App, label: string, to: string) {
  await app.press(`role:button[${label}]`);
  await app.wait(100);
  await app.clear(`label:${label}`);
  await app.type(`label:${label}`, to);
  await app.keyboard.press("enter");
  await app.wait(150);
}
async function search(app: App, words: string) {
  await app.clear("id:find-setting");
  await app.type("id:find-setting", words);
  await app.wait(200);
}
/** What src/try-preferences.tsx has pressed as from a keyboard, which needs sway and wtype. */
const REAL = ["ctrl+shift+d", "ctrl+b", "f5", "escape", "backspace"] as const;
const real = (app: App, keys: (typeof REAL)[number]) => app.keyboard.press(`mod+alt+${REAL.indexOf(keys) + 1}`);
/** Presses the keys of a command, and then others. */
async function give(app: App, command: string, keys: (typeof REAL)[number]) {
  await app.press(`role:button[Keys for ${command}]`);
  await app.waitFor("id:press-keys");
  await app.wait(100);
  await real(app, keys);
}

test("it opens as a tab, comes to the front again and is remembered", async () => {
  const app = await start();
  await page(app);
  expect([app.count("role:tab[Preferences]"), chosen(app, "Preferences")]).toEqual([1, true]);
  // The search field has the cursor.
  await app.keyboard.press("l");
  await app.wait(150);
  expect(app.value("id:find-setting")).toBe("l");
  await app.clear("id:find-setting");
  // No part without a setting, and no word about what may come.
  expect([app.count("role:button[Models]"), app.count("role:button[Agents]")]).toEqual([1, 1]);
  await app.wait(300);
  await shot(app, "preferences-general");
  await app.press("role:tab[game-design.md]");
  expect(chosen(app, "Preferences")).toBe(false);
  await app.keyboard.press("mod+,");
  await app.wait(150);
  expect([app.count("role:tab[Preferences]"), chosen(app, "Preferences")]).toEqual([1, true]);
  // Beside a scene.
  await app.keyboard.press("mod+\\");
  await app.waitFor("role:tablist[Tabs at the right]");
  await app.press("role:tab[first-bounce]");
  await app.waitFor("id:stage");
  await app.wait(400);
  expect(app.count("id:find-setting")).toBe(1);
  await shot(app, "preferences-beside-scene");
  await app.wait(900);
  const again = await start({ ...large, storage: app.storage() });
  await again.waitFor("role:tab[Preferences]");
  await again.waitFor("id:find-setting");
  await again.waitFor("id:stage");
}, 90000);

test("a setting is changed and put back, yours and the project's", async () => {
  const app = await start();
  await write(app, 1);
  await until(app, () => file(app, MINE).includes("again and again"));
  await page(app, "General");
  await type(app, WIDTH, "12");
  await until(app, () => file(app, MINE).includes("width: 12"));
  expect(file(app, MINE)).toBe("# mine\nlook: { text: 14 } # letters\nplayback:\n  # again and again\n  loop: false\ndrawing:\n  width: 12\n");
  const back = `role:button[Put back: ${WIDTH}]`;
  expect(app.count(back)).toBe(1);
  await shot(app, "preferences-changed");

  // A new line on a new scene is that wide.
  await app.press("role:button[New file]");
  await app.press("role:menuitem[New scene]");
  await app.type("id:new-name", "Wide lines");
  await app.keyboard.press("enter");
  await app.waitFor("role:tab[wide-lines]");
  await app.press("role:button[Line (L)]");
  await app.drag("id:stage", { x: 90, y: 70 });
  await app.waitFor("Selected shape");
  expect(value(app, "Outline width")).toBe("12");

  await page(app);
  await app.press(back);
  await until(app, () => !file(app, MINE).includes("width"));
  expect(app.count(back)).toBe(0);
  expect(value(app, WIDTH)).toBe("4");

  // The same for this project. Yours says that it does not count.
  const before = file(app, "strobe.yaml");
  await app.press(`role:button[This project: ${WIDTH}]`);
  await type(app, WIDTH, "9");
  await until(app, () => file(app, "strobe.yaml").includes("width: 9"));
  expect(file(app, MINE)).not.toContain("width");
  expect(app.count(back)).toBe(1);
  await app.press(`role:button[Mine: ${WIDTH}]`);
  await app.waitFor("text:This project uses 9.");
  await app.press(`role:button[This project: ${WIDTH}]`);
  await app.press(back);
  await until(app, () => file(app, "strobe.yaml") === before);
  expect(app.count("role:button[Dismiss]")).toBe(0);
}, 90000);

test("search finds a setting, and the page follows the file", async () => {
  const app = await start();
  await page(app);
  await search(app, "again at the end");
  expect([app.count("id:playback.loop"), app.count("id:sound.on")]).toEqual([1, 0]);
  await search(app, "loop");
  // The setting, and the command with that word, each under the name of its part.
  expect([app.count("id:playback.loop"), app.count("id:shortcuts.loop"), app.count("id:playback.captions")]).toEqual([1, 1, 0]);
  await shot(app, "preferences-search");
  const on = () => app.accessibility("role:switch[Whether playing begins again at the end.]")?.checked;
  expect(on()).toBe("true");
  await write(app, 1);
  await until(app, () => on() === "false");
  await app.press("role:switch[Whether playing begins again at the end.]");
  await until(app, () => file(app, MINE).includes("  # again and again\n  loop: true\n"));
  await search(app, "nothing like this");
  await app.waitFor("text:Nothing has these words. Try fewer.");
}, 60000);

test("a mistake stands over its row, and Open the file goes to its line", async () => {
  const app = await start();
  await page(app, "Look");
  await write(app, 2);
  const says = "preferences.yaml:4: look.text is 99. It takes a number from 10 to 28.";
  await app.waitFor(`role:alert[${says}]`);
  await app.wait(200);
  await shot(app, "preferences-mistake");
  await app.press("role:button[Open the file]");
  await app.waitFor("role:tab[preferences.yaml]");
  await app.waitFor("text:Line 4, column 1");
  await app.wait(300);
  await shot(app, "preferences-file");
  // A file that cannot be read: its rows cannot be changed.
  await write(app, 3);
  await page(app, "Look");
  await until(app, () => all(app).includes("Until this is mended"));
  await app.press("role:button[The size of the text in documents and code.]").catch(() => undefined);
  await app.wait(200);
  expect(file(app, MINE)).toBe("look: a: b\n");
  expect(app.count("label:The size of the text in documents and code.")).toBe(1);
  await shot(app, "preferences-broken");
  await write(app, 5);
  await until(app, () => !all(app).includes("Until this is mended"));
}, 60000);

test("what Strobe sees is copied, and nothing private is in it", async () => {
  const app = await start(small);
  await page(app, "General");
  await app.waitFor("Something does not work? Copy what Strobe sees.");
  await app.press("role:button[Copy what Strobe sees]");
  await app.waitUntil(() => app.clipboard()?.startsWith("strobe ") === true, { timeout: 10000 });
  await app.waitFor("Copied");
  await shot(app, "preferences-doctor");
  const says = app.clipboard()!;
  for (const line of ["This computer", "graphics card", "Settings", ", open in this window", "Agents"]) expect(says).toContain(line);
  // Another test may have left something wrong in the project.
  expect(says).toMatch(/check +(nothing found|\d+ things? (is|are) wrong)/);
  expect(says).toMatch(/\.\. {2}window +open/);
  await search(app, "does not work");
  expect(app.count("id:doctor")).toBe(1);
  await search(app, "loop");
  expect(app.count("id:doctor")).toBe(0);
}, 60000);

test("shortcuts are changed on the page", async () => {
  const app = await start();
  await page(app, "Shortcuts");
  await shot(app, "preferences-shortcuts");
  const right = () => app.count("role:tablist[Tabs at the right]");
  await give(app, "Split", "ctrl+shift+d");
  await until(app, () => file(app, SHORTCUTS) === "split: ctrl+shift+d\n");
  await app.keyboard.press("mod+\\");
  await app.wait(300);
  expect(right()).toBe(0);
  await app.keyboard.press("mod+shift+d");
  await app.waitFor("role:tablist[Tabs at the right]");
  await app.keyboard.press("mod+shift+d");
  await app.waitFor("role:tablist[Tabs at the right]", { state: "gone" });
  // The menu says it.
  await app.press("role:button[Menu]");
  await app.press("role:button[View]");
  await app.wait(300);
  expect(all(app)).toContain("Split\nCtrl+Shift+D");
  await app.keyboard.press("escape");
  await app.wait(200);

  // Nothing else happens while the new keys are pressed: Ctrl+B hides the panel otherwise.
  await page(app, "Shortcuts");
  await give(app, "Split", "ctrl+b");
  await app.waitFor("text:Ctrl+B is Show or hide the panel. Use it here?");
  expect(app.count("id:panel")).toBe(1);
  await shot(app, "preferences-taken");
  await app.press("role:button[Use it here]");
  await until(app, () => file(app, SHORTCUTS).includes("panel: none") || file(app, SHORTCUTS).includes('panel: "none"'));
  expect(file(app, SHORTCUTS)).toContain("split: ctrl+b");
  expect(value(app, "Keys for Show or hide the panel")).toBe("none");

  // A function key is refused, and it goes on listening. Escape leaves, Backspace takes them away.
  await give(app, "Split", "f5");
  await app.waitFor("text:Strobe does not use function keys. Pick another.");
  await real(app, "escape");
  await app.waitFor("id:press-keys", { state: "gone" });
  expect(value(app, "Keys for Split")).toBe("Ctrl+B");
  await give(app, "Split", "backspace");
  await until(app, () => value(app, "Keys for Split") === "none");

  // In the file: refused with its line, and the others count.
  await write(app, 4);
  await app.waitFor("role:alert[shortcuts.yaml:2: shortcuts.split is \"f5\". Strobe does not use function keys. Pick another.]");
  await until(app, () => value(app, "Keys for Show or hide the panel") === "Ctrl+Shift+U");
  expect(value(app, "Keys for Split")).toBe("Ctrl+\\");
  await app.keyboard.press("mod+shift+u");
  await app.waitFor("id:panel", { state: "gone" });
}, 90000);

test("the list under Help leads to the page", async () => {
  const app = await start();
  await app.press("role:button[Menu]");
  await app.press("role:button[Help]");
  await app.press("role:menuitem[Keyboard shortcuts]");
  await app.press("role:button[Change the shortcuts]");
  await app.waitFor("role:button[Keys for Split]");
}, 60000);

test("layouts are used, renamed and removed", async () => {
  const app = await start();
  await page(app, "Layouts");
  await shot(app, "preferences-layouts");
  expect([app.count("role:button[Remove Drawing]"), app.count("role:button[Rename Drawing]")]).toEqual([0, 0]);
  await app.press("role:button[Use Code]");
  await app.waitUntil(() => app.layout("id:panel")?.x === 0);
  await app.keyboard.press("mod+k");
  await app.waitFor("label:Find");
  await app.type("label:Find", "Save this layout");
  await app.wait(150);
  await app.keyboard.press("enter");
  await app.type("id:new-name", "Night");
  await app.keyboard.press("enter");
  await app.waitFor("id:layouts.Night");
  await app.press("role:button[Rename Night]");
  await app.wait(100);
  await app.clear("label:New name for Night");
  await app.type("label:New name for Night", "Late one");
  await app.keyboard.press("enter");
  await app.waitFor("id:layouts.Late one");
  await until(app, () => file(app, LAYOUTS).startsWith("Late one:"));
  await app.press("role:button[Remove Late one]");
  await app.waitFor("id:layouts.Late one", { state: "gone" });
  await until(app, () => !file(app, LAYOUTS).includes("Late one"));
}, 60000);

test("a setting of any kind has a row by itself", async () => {
  const app = await start();
  await write(app, 8);
  await page(app, "Look");
  for (const kind of ["yesno", "number", "words", "color", "few", "many", "part", "size", "keys"]) expect([kind, app.count(`id:try.${kind}`)]).toEqual([kind, 1]);
  expect([app.count("role:switch[Try a switch.]"), app.count("role:button[Try a few choices. two]"), app.count("role:button[Try many choices.]"), app.count("role:button[Try a size. Width]")]).toEqual([1, 1, 1, 1]);
  await shot(app, "preferences-kinds");
  await app.press("role:button[Try a few choices. two]");
  await until(app, () => file(app, MINE).includes("few: two"));
  await type(app, "Try a size. Height", "7");
  await until(app, () => file(app, MINE).includes("size: [3, 7]"));
}, 60000);

test("a model behind a web address is added with its key, and tried", async () => {
  const MODELS = "config/models.yaml";
  const KEY = "my-very-secret-key";
  const app = await start();
  await write(app, 9);
  await until(app, () => !!app.storage().service);
  const service = app.storage().service;
  await page(app, "Models");
  await app.waitFor("role:button[bad for image]");
  // The key it names is not there yet.
  await until(app, () => all(app).includes("There is no key example yet."));
  await shot(app, "models");

  await app.press("role:button[Add for image]");
  await app.press("role:menuitem[Web address]");
  await app.type("label:Name of the new one", "balls");
  await app.type("label:The web address to send to.", `${service}/ball`);
  await shot(app, "models-adding");
  await app.press("role:button[Add it]");
  await app.waitFor("role:button[Try balls]");
  await until(app, () => file(app, MODELS).includes("  balls:\n") && file(app, MODELS).includes(`url: ${service}/ball`));

  // A new key, from the form.
  await app.press("role:button[Key of balls]");
  await app.press("role:menuitem[New key…]");
  await app.type("label:Name of the key of balls", "example");
  await app.type("label:The key of balls", KEY);
  await shot(app, "models-new-key");
  await app.keyboard.press("enter");
  await until(app, () => file(app, "config/keys.yaml").includes(KEY) && file(app, MODELS).includes("key: example"));
  await until(app, () => value(app, "Key of balls") === "example");
  expect(all(app)).not.toContain("There is no key example yet.");

  // The first time it says that this is a real request. Without result, it says what line is missing.
  await app.press("role:button[Try balls]");
  await app.waitFor("text:This asks the service for one small thing, and may cost something.");
  await shot(app, "models-asks-first");
  await app.press("role:button[Ask balls]");
  await app.waitFor("role:alert[The answer has data, a list of 1, with b64_json (text). Add result: data.*.b64_json]");
  await app.press("role:button[Copy the answer]");
  await app.press("role:button[How balls is asked]");
  await app.type("label:Where the result is of balls", "data.*.b64_json");
  await app.keyboard.press("enter");
  await until(app, () => file(app, MODELS).includes("result: data.*.b64_json"));
  await app.type("label:Later: seconds of balls", "2.5");
  await app.keyboard.press("enter");
  await until(app, () => file(app, MODELS).includes("every: 2.5"));
  await app.clear("label:Later: seconds of balls");
  await app.keyboard.press("enter");
  await until(app, () => !file(app, MODELS).includes("every"));
  await app.press("role:button[Try balls]");
  await app.waitFor("id:tried");
  await app.wait(400);
  await shot(app, "models-tried");

  // One that fails: its reason is shown, and the key in it is not.
  await app.press("role:button[bad for image]");
  await app.press("role:button[Try bad]");
  await until(app, () => all(app).includes("The service answered 400: Nothing is made here for"));
  expect(all(app)).toContain("•••");
  await shot(app, "models-failed");
  // The usual one was the first in the file.
  await app.press("role:radio[Use balls for image]");
  await until(app, () => file(app, MODELS).includes("use: balls"));
  await app.press("role:button[Remove balls]");
  await until(app, () => !file(app, MODELS).includes("balls"));
  expect(file(app, MODELS).startsWith("# mine\n")).toBe(true);

  await page(app, "Keys");
  await app.waitFor("text:set, in keys.yaml");
  await shot(app, "keys");
  await app.type("label:Name of the new key", "second");
  await app.type("label:The new key", "another-long-key");
  await app.keyboard.press("enter");
  await app.waitFor("id:keys.second");
  expect(app.value("label:The new key")).toBe("");
  await app.press("role:button[Replace example]");
  await app.wait(100);
  await app.type("label:New key for example", "a-newer-long-key");
  await app.keyboard.press("enter");
  await until(app, () => file(app, "config/keys.yaml").includes("example: a-newer-long-key"));
  await app.press("role:button[Remove second]");
  await app.waitFor("id:keys.second", { state: "gone" });
  // No key is in what the engine tells the window, nor on the page.
  for (const key of [KEY, "another-long-key", "a-newer-long-key"]) for (const text of [file(app, "told"), all(app), file(app, "strobe.yaml")]) expect(text.includes(key)).toBe(false);
}, 120000);

test("it looks calm when there is less room", async () => {
  const app = await start(small);
  await write(app, 9);
  await until(app, () => !!app.storage().service);
  for (const part of ["General", "Layouts", "Shortcuts", "Models", "Keys"]) {
    await page(app, part);
    if (part === "Models") {
      await app.waitFor("role:button[bad for image]");
      await app.press("role:button[bad for image]");
      await app.press("role:button[How bad is asked]");
      await app.wait(200);
    }
    await shot(app, `preferences-small-${part.toLowerCase()}`);
  }
  await search(app, "loop");
  await shot(app, "preferences-small-search");
  await search(app, "");
  const wide = await start();
  await page(wide);
  await wide.keyboard.press("mod+\\");
  await wide.waitFor("role:tablist[Tabs at the right]");
  for (const part of ["General", "Layouts", "Shortcuts"]) {
    await wide.press(`role:button[${part}]`);
    await wide.wait(200);
    await shot(wide, `preferences-beside-${part.toLowerCase()}`);
  }
  await search(wide, "loop");
  await shot(wide, "preferences-beside-search");
}, 90000);
