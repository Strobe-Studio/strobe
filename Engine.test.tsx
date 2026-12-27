// A trial (plan 061): scripts in an engine of their own, inside the real window. Plan 550 replaces it.
import { type App, expect, open, test } from "nsh/test";

const start = async () => {
  const app = await open("./src/try-engine.tsx", { width: 1500, height: 920 });
  await app.waitFor("role:tab[game-design.md]");
  await app.waitFor("text:Ready");
  return app;
};
const shot = (app: App, name: string) => app.screenshot(`.nsh/shots/engine-${name}.png`);
const playSome = async (app: App) => {
  await app.press("role:button[Play (Space)]");
  await app.wait(300);
  expect(app.count("text:Frame 1 of 48")).toBe(0);
  await app.press("role:button[Stop (Space)]");
};

test("a second engine answers beside the window's", async () => {
  const app = await start();
  await app.press("role:button[Add]");
  await app.waitFor("text:1. 2");
  await playSome(app);
  await app.press("role:button[Add again]");
  await app.waitFor("text:2. 2");
  await shot(app, "answer");
  await app.press("role:button[Fail]");
  await app.waitUntil(() => app.texts().some((t) => t.includes("nothing is not defined") && t.includes("script:2")));
  await app.press("role:button[Never end]");
  await app.waitUntil(() => app.texts().some((t) => t.includes("longer than 0.5 seconds")));

  // The window goes on while a script counts for 2 seconds.
  await app.press("role:button[Count]");
  await app.waitFor("text:Running");
  // Not by playing: a step waits up to 2 seconds for the window to come to rest.
  await app.press("role:button[Last frame (End)]");
  await app.waitFor("text:Frame 48 of 48");
  expect(app.count("text:Running")).toBe(1);
  await shot(app, "busy");
  await app.press("role:button[First frame (Home)]");
  await app.waitFor("text:Frame 1 of 48");
  const counted = () => app.texts().find((t) => t.startsWith("5. counted"));
  await app.waitUntil(() => !!counted(), { timeout: 10000 });
  expect(Number(/waited (\d+) ms/.exec(counted()!)![1])).toBeLessThan(1000);

  await app.press("role:button[Two at once]");
  await app.waitFor("text:6. side by side", { timeout: 15000 });

  await app.press("role:button[200 rounds]");
  await app.waitFor("text:0. 200", { timeout: 30000 });
  await playSome(app);
  await app.press("role:button[Last frame (End)]");
  await app.waitFor("text:Frame 48 of 48");
  await shot(app, "after");
  // Closing the window ends the program. Its exit code cannot be read here: scripts/try-engine.sh reads that of the built one.
  await expect(app.window("main").pressClose()).rejects.toThrow("the host left");
}, 120000);
