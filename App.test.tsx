// Run with scripts/test.sh: it gives the app a fresh copy of the example to work on.
import { expect, open, test } from "nsh/test";

const window = { width: 1500, height: 920 };

test("draws a start and an end, and plays the middle", async () => {
  const app = await open("./App.tsx", window);
  await app.waitFor("text:First bounce");
  await app.screenshot(".nsh/shots/open.png");

  // It has a sound. When that cannot play, a message says so.
  await app.press("role:button[Play (Space)]");
  await app.wait(700);
  await app.press("role:button[Stop (Space)]");
  expect(app.count("role:button[Dismiss]")).toBe(0);

  // A new scene: one ellipse, moved on a later frame.
  await app.press("role:button[New scene]");
  await app.type("id:new-name", "Test ride");
  await app.keyboard.press("enter");
  await app.waitFor("role:button[Open test-ride]");
  // Room to draw, however small the window is.
  await app.press("role:button[Close document]");
  await app.press("role:button[Ellipse (O)]");
  await app.drag("id:stage", { x: 90, y: 70 });
  await app.waitFor("Selected shape");
  await app.screenshot(".nsh/shots/drawn.png");
  await app.press("role:button[Fill #ec4899]");
  for (let i = 0; i < 20; i++) await app.keyboard.press("right");
  await app.waitFor("text:Frame 21 of 48  (0.83s)");
  // The first corner is mid-stage: pulling it back makes the ellipse larger.
  await app.drag("id:stage", { x: -150, y: -70 });
  await app.press("role:button[In between: Smooth]");
  for (let i = 0; i < 10; i++) await app.keyboard.press("left");
  await app.waitFor("text:Frame 11 of 48  (0.42s)");
  await app.screenshot(".nsh/shots/between.png");
  await app.press("role:button[Play (Space)]");
  await app.wait(900);
  await app.press("role:button[Stop (Space)]");
  expect(app.count("text:Frame 11 of 48  (0.42s)")).toBe(0);

  // Writing a document, which saves itself.
  await app.press("role:button[Open game-design]");
  await app.press("role:button[Write]");
  await app.wait(300);
  await app.type("label:Document text", "# Written in the test");
  await app.press("role:button[Open ball]");
  await app.press("role:button[Write]");
  await app.wait(300);
  await app.screenshot(".nsh/shots/write.png");
  await app.wait(1200);
});
