// Run with bin/test: it gives the app a fresh copy of the example to work on.
import { type App, expect, open, test } from "nsh/test";

const large = { width: 1500, height: 920 };
const shot = (app: App, name: string) => app.screenshot(`.nsh/shots/${name}.png`);
const chosen = (app: App, tab: string) => app.accessibility(`role:tab[${tab}]`)?.selected === true;
/** Opens a file by its name. */
async function find(app: App, name: string) {
  await app.keyboard.press("mod+k");
  await app.waitFor("label:Find");
  await app.type("label:Find", name);
  await app.wait(150);
  await app.keyboard.press("enter");
  await app.waitFor("label:Find", { state: "gone" });
}

test("draws a start and an end, and plays the middle", async () => {
  const app = await open("./App.tsx", large);
  await app.waitFor("role:tab[game-design.md]");
  await app.wait(500);
  await shot(app, "write");

  // It has a sound. When that cannot play, a message says so.
  await app.press("role:tab[first-bounce]");
  await app.press("role:button[Play the scene (Space)]");
  await app.wait(700);
  await shot(app, "scene");
  await app.press("role:button[Stop the scene (Space)]");
  expect(chosen(app, "first-bounce")).toBe(true);
  expect(app.count("role:button[Dismiss]")).toBe(0);

  // A new scene: one ellipse, moved on a later frame.
  await app.press("role:button[New file]");
  await app.press("role:menuitem[New scene]");
  await app.type("id:new-name", "Test ride");
  await shot(app, "name");
  await app.keyboard.press("enter");
  await app.waitFor("role:tab[test-ride]");
  await app.press("role:button[Ellipse (O)]");
  await app.drag("id:stage", { x: 90, y: 70 });
  // Drawing brings Properties forward.
  await app.waitFor("Selected shape");
  expect(app.count("role:button[New file]")).toBe(0);
  await app.press("role:button[Fill colour]");
  await app.wait(300);
  await shot(app, "colour");
  await app.press("role:button[Fill #ec4899]");
  await app.keyboard.press("escape");
  for (let i = 0; i < 20; i++) await app.keyboard.press("right");
  await app.waitFor("text:Frame 21 of 48");
  // The first corner is mid-stage: pulling it back makes the ellipse larger.
  await app.drag("id:stage", { x: -150, y: -70 });
  await app.press("role:button[In between: Smooth]");
  for (let i = 0; i < 10; i++) await app.keyboard.press("left");
  await app.waitFor("text:Frame 11 of 48");
  await shot(app, "between");
  await app.press("role:button[Play the scene (Space)]");
  await app.wait(900);
  await app.press("role:button[Stop the scene (Space)]");
  expect(app.count("text:Frame 11 of 48")).toBe(0);

  // Writing in two documents, which save themselves.
  await app.press("role:tab[game-design.md]");
  await app.wait(300);
  await app.type("label:Document text", "# Written in the test");
  await find(app, "ball.md");
  await app.waitFor("role:tab[ball.md]");
  await app.wait(300);
  await app.type("label:Document text", "Also here. ");
  await app.wait(1300);
  await shot(app, "typed");
  expect(app.count("role:button[Dismiss]")).toBe(0);
}, 90000);

test("keeps tabs, sides and what was typed", async () => {
  const app = await open("./App.tsx", large);
  await app.waitFor("role:tab[game-design.md]");
  await find(app, "art-style");
  await app.waitFor("role:tab[art-style.md]");

  // Going away right after typing loses nothing.
  await app.wait(300);
  await app.type("label:Document text", "Quickly. ");
  await app.press("role:tab[game-design.md]");
  await app.press("role:tab[art-style.md]");
  await app.wait(200);
  expect(app.texts().join("\n")).toContain("Quickly. ");

  // Closing saves it, and opening it again shows it in the same place.
  await app.keyboard.press("mod+w");
  await app.waitFor("role:tab[art-style.md]", { state: "gone" });
  await app.keyboard.press("mod+shift+t");
  await app.waitFor("role:tab[art-style.md]");
  expect(chosen(app, "art-style.md")).toBe(true);
  await app.wait(300);
  expect(app.texts().join("\n")).toContain("Quickly. ");

  // Two sides: the document stays while the scene plays.
  await app.keyboard.press("mod+\\");
  await app.waitFor("role:tablist[Tabs at the right]");
  await app.press("role:tab[first-bounce]");
  await app.wait(400);
  await shot(app, "split");
  expect(chosen(app, "art-style.md") && chosen(app, "first-bounce")).toBe(true);
  await app.press("role:button[Play the scene (Space)]");
  await app.wait(300);
  expect(app.count("text:Frame 1 of 48")).toBe(0);
  await app.press("role:button[Stop the scene (Space)]");
  await app.keyboard.press("mod+\\");
  await app.waitFor("role:tablist[Tabs at the right]", { state: "gone" });
  // Three files, and Files and Properties.
  expect(app.count("role:tab")).toBe(5);

  // A tab dragged along the row goes there.
  await app.drag("role:tab[art-style.md]", "role:tab[game-design.md]");
  await app.wait(200);
  await shot(app, "dragged");

  // The finder runs commands too.
  await find(app, "Hide the panel");
  await app.wait(200);
  expect(app.count("role:button[New file]")).toBe(0);
  await app.keyboard.press("mod+b");
  await app.waitFor("role:button[New file]");
  await app.keyboard.press("mod+.");
  await app.wait(300);
  expect(app.count("role:tab")).toBe(0);
  await shot(app, "focus");
  await app.keyboard.press("mod+.");
  await app.waitFor("role:tab[first-bounce]");
  expect(app.count("role:button[Dismiss]")).toBe(0);
}, 90000);

test("the shortcuts work while writing", async () => {
  const app = await open("./App.tsx", large);
  await app.waitFor("role:tab[game-design.md]");
  // A scene beside the document: its tools must not hear the letters.
  await app.keyboard.press("mod+\\");
  await app.waitFor("role:tablist[Tabs at the right]");
  await app.wait(300);
  const write = () => app.type("label:Document text", "vrolnk., ");
  await write();
  await app.wait(200);
  await shot(app, "writing");
  const all = () => app.texts().join("\n");
  expect(all()).toContain("vrolnk., ");
  expect(all()).toContain("Frame 1 of 48");
  expect(app.accessibility("role:button[Move (V)]")?.selected).toBe(true);

  await app.keyboard.press("mod+s");
  await app.keyboard.press("mod+b");
  await app.waitFor("role:button[New file]", { state: "gone" });
  await write();
  await app.keyboard.press("mod+b");
  await app.waitFor("role:button[New file]");
  await write();
  await app.keyboard.press("mod+.");
  await app.waitFor("role:tab[first-bounce]", { state: "gone" });
  await write();
  await app.keyboard.press("mod+.");
  await app.waitFor("role:tab[first-bounce]");
  await write();
  await app.keyboard.press("mod+k");
  await app.waitFor("label:Find");
  await app.keyboard.press("escape");
  await app.waitFor("label:Find", { state: "gone" });
  await write();
  await app.keyboard.press("mod+\\");
  await app.waitFor("role:tablist[Tabs at the right]", { state: "gone" });
  await write();
  await app.keyboard.press("ctrl+tab");
  await app.wait(200);
  expect(chosen(app, "first-bounce")).toBe(true);
  await app.keyboard.press("ctrl+shift+tab");
  await app.wait(200);
  expect(chosen(app, "game-design.md")).toBe(true);
  await write();
  await app.keyboard.press("mod+w");
  await app.waitFor("role:tab[game-design.md]", { state: "gone" });
  expect(app.count("role:button[Dismiss]")).toBe(0);
}, 90000);

test("the open tabs come back", async () => {
  const before = await open("./App.tsx", large);
  await before.waitFor("role:tab[game-design.md]");
  await find(before, "ball.md");
  await before.waitFor("role:tab[ball.md]");
  await before.keyboard.press("mod+\\");
  await before.waitFor("role:tablist[Tabs at the right]");
  await before.wait(300);
  const storage = before.storage();
  const app = await open("./App.tsx", { ...large, storage });
  await app.waitFor("role:tablist[Tabs at the right]");
  // Three files, and Files and Properties.
  expect(app.count("role:tab")).toBe(5);
  expect(chosen(app, "ball.md")).toBe(true);
}, 60000);

test("the panel, the footer and exporting", async () => {
  const app = await open("./App.tsx", large);
  await app.waitFor("role:tab[game-design.md]");
  const all = () => app.texts().join("\n");
  // A text page has no properties, and opening a scene leaves Files where it is.
  expect(app.count("role:tab[Properties]")).toBe(0);
  await app.press("first-bounce >> nth=1");
  await app.waitFor("role:tab[Properties]");
  expect(chosen(app, "Files")).toBe(true);
  expect(all()).toContain("48 frames");
  await app.press("role:button[Show both at once]");
  await app.waitFor("role:button[Fill colour]");
  expect(app.count("role:button[New file]")).toBe(1);
  await shot(app, "both");
  await app.press("role:tab[Files]");
  await app.waitFor("role:button[Fill colour]", { state: "gone" });

  // A folder closes, and stays closed the next time.
  await app.press("audio");
  await app.waitFor("text:bounce.wav", { state: "gone" });

  // The transport.
  await app.press("role:button[Last frame (End)]");
  await app.waitFor("text:Frame 48 of 48");
  await app.press("role:button[First frame (Home)]");
  await app.waitFor("text:Frame 1 of 48");
  await app.press("role:button[Play once]");
  await app.press("role:button[Play the scene (Space)]");
  await app.waitFor("text:Frame 48 of 48", { timeout: 8000 });
  await app.waitFor("role:button[Play the scene (Space)]");
  await app.press("role:button[Play in a loop]");
  // In a loop it goes past the end, and the sound starts again without a complaint.
  await app.press("role:button[Play the scene (Space)]");
  await app.wait(4500);
  expect(app.count("role:button[Stop the scene (Space)]")).toBe(1);
  await app.press("role:button[Stop the scene (Space)]");
  expect(app.count("role:button[Dismiss]")).toBe(0);
  await app.press("role:button[First frame (Home)]");
  await app.waitFor("text:Frame 1 of 48");

  // A link to nowhere is counted, and the list opens its file.
  await find(app, "ball.md");
  await app.wait(300);
  await app.type("label:Document text", "[[nowhere]] ");
  await app.waitFor("role:button[1 problem]", { timeout: 15000 });
  await app.press("role:tab[first-bounce]");
  await app.press("role:button[1 problem]");
  await app.wait(300);
  await app.press("role:button[docs/ball.md: [[nowhere]] leads nowhere]");
  await app.wait(200);
  expect(chosen(app, "ball.md")).toBe(true);
  expect(all()).toContain("words");

  // The scene used last is exported, also with a document in front.
  await app.press("role:button[Export]");
  await app.press("text:This frame as a picture (PNG)");
  await app.waitFor("role:button[Start the export]");
  await app.wait(200);
  await app.press("role:button[Start the export]");
  await app.waitFor("text:Exported first-bounce-1.png", { timeout: 20000 });
  await app.keyboard.press("mod+shift+e");
  await app.waitFor("role:button[As drawn]");
  await app.press("role:button[As drawn]");
  await app.wait(200);
  await shot(app, "export");
  await app.press("role:button[Start the export]");
  await app.waitFor("text:Exported first-bounce.mp4", { timeout: 60000 });
  await app.waitFor("first-bounce.mp4");
  await shot(app, "exported");
  await app.press("role:button[Put this away]");
  // The new files in the list left the open document as it was typed.
  expect(app.texts().some((t) => t.includes("nowhere"))).toBe(true);
  const again = await open("./App.tsx", { ...large, storage: app.storage() });
  await again.waitFor("role:tab[ball.md]");
  await again.wait(300);
  expect(again.count("text:audio")).toBe(1);
  expect(again.count("text:bounce.wav")).toBe(0);
}, 180000);

test("the menu opens at once, and menus close again", async () => {
  const app = await open("./App.tsx", large);
  await app.waitFor("role:tab[game-design.md]");
  const items = () => app.count("role:menuitem");
  await app.press("role:button[Menu]");
  await app.waitFor("text:Open project");
  await shot(app, "menu");
  // Moving along the names changes the menu, without a press.
  await app.hover("role:button[View]");
  await app.waitFor("text:Previous tab");
  expect(app.count("text:Open project")).toBe(0);
  await shot(app, "menu-view");
  await app.press("role:button[Menu]");
  await app.waitFor("role:tab[game-design.md]");
  await app.wait(400);
  expect(items()).toBe(0);
  // Choosing puts the tabs back too.
  await app.press("role:button[Menu]");
  await app.hover("role:button[Help]");
  await app.press("role:menuitem[Keyboard shortcuts]");
  await app.waitFor("text:Keyframe");
  await app.keyboard.press("escape");
  await app.waitFor("text:Keyframe", { state: "gone" });

  // In the files: a press beside the menu closes it.
  await app.rightClick("text:ball.md");
  await app.waitFor("role:menuitem[Open to the side]");
  await app.press("role:tab[first-bounce]");
  await app.waitFor("role:menuitem[Open to the side]", { state: "gone" });
  await app.rightClick("text:ball.md");
  await app.waitFor("role:menuitem[Open to the side]");
  await app.press("role:menuitem[Open]");
  await app.waitFor("role:tab[ball.md]");
  expect(items()).toBe(0);
}, 60000);
