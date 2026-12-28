// Pictures: they open as large as fits, and can be looked at closer. Run with bin/test Picture.
import { type App, expect, open, test } from "nsh/test";

/** bin/test puts two into the project: ball.png with 16 by 16 pixels, and area.png with 1200 by 900. */
async function start(app: App, name: string) {
  await app.keyboard.press("mod+k");
  await app.waitFor("label:Find");
  await app.type("label:Find", name);
  await app.wait(300);
  await app.keyboard.press("enter");
  await app.waitFor(`role:tab[${name}]`);
  await app.waitUntil(() => zoom(app) > 0 && zoom(app) !== 100);
}
const zoom = (app: App) => parseInt(app.accessibility("role:button[Fit the picture]")?.value ?? "0");

test("a small picture fills the room in whole steps, and a large one fits", async () => {
  const app = await open("./App.tsx", { width: 1000, height: 640 });
  await app.waitFor("role:tab[game-design.md]");
  await app.wait(1500);

  await start(app, "ball.png");
  const fits = zoom(app);
  expect(fits).toBeGreaterThan(1500);
  expect(fits % 100).toBe(0);
  await app.screenshot(".nsh/shots/picture-fits.png");

  const closer = ["Ctrl+Plus", "Ctrl++", "Ctrl+=", "⌘+"].map((k) => `role:button[Closer (${k})]`).find((s) => app.count(s) > 0);
  await app.press(closer ?? "role:button[Closer]");
  expect(zoom(app)).toBeGreaterThan(fits);
  await app.screenshot(".nsh/shots/picture-closer.png");
  await app.keyboard.press("mod+1");
  expect(zoom(app)).toBe(100);
  await app.keyboard.press("mod+plus");
  expect(zoom(app)).toBe(200);
  await app.keyboard.press("mod+minus");
  expect(zoom(app)).toBe(100);
  // Dragged, it moves and keeps its size.
  for (let i = 0; i < 12; i++) await app.keyboard.press("mod+plus");
  const large = zoom(app);
  await app.drag("id:picture", { x: 120, y: 60 });
  expect(zoom(app)).toBe(large);
  await app.screenshot(".nsh/shots/picture-moved.png");
  await app.keyboard.press("mod+0");
  expect(zoom(app)).toBe(fits);

  await start(app, "area.png");
  expect(zoom(app)).toBeLessThan(100);
  await app.screenshot(".nsh/shots/picture-large.png");
}, 60000);
