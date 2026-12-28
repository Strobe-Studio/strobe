---
name: verify
description: Use before saying any change to Strobe is finished, and to take screenshots of the window.
---

# Checking your work

1. `cargo test -q` for the engine.
2. `nsh check` for the window's types.
3. `bin/test` for everything. It opens the real window on a copy of the example, without sound, and leaves pictures in `.nsh/shots/`.
4. **Look at the pictures.** A passing test does not notice clipped text or a panel in the wrong place.

For one picture without writing a test: `bin/shot out.png --project my-copy --open level-1 --size 1000x640`.

## A quick window test of your own

Write `Something.test.tsx` in the root, then delete it:

```tsx
import { open, test } from "nsh/test";
test("shows the thing", async () => {
  const app = await open("./App.tsx", { width: 1500, height: 920 });
  await app.waitFor("text:First bounce");
  await app.screenshot(".nsh/shots/thing.png");
}, 60000);
```

```sh
cp -r examples/first-bounce /some/temporary/folder
STROBE_STATE=fresh STROBE_MUTE=1 STROBE_PROJECT=/some/temporary/folder bin/hidden nsh test --target linux Something.test.tsx
```

- The third argument of `test` is its time limit in milliseconds. The default is 30 seconds.
- A test file cannot import `strobe-native` or see the app's variables. Test through the window.
- With `STROBE_STATE=fresh` each start has settings and remembered things of its own. `open("./App.tsx", { storage: before.storage() })` goes on where another start stopped. A test cannot read or write files; `src/try-settings.tsx` does it for `Settings.test.tsx`.
- `bin/test` runs every `*.test.tsx` in the root on the same copy of the example. Make a scene of your own with a name of its own, and leave no problems behind: `App.test.tsx` expects exactly one.
- `role:button[New file]` is there only while the panel shows Files. `role:tab` counts the panel's tabs too.
- A menu line with a shortcut is found by `text:Its label`. Menus and other popups are windows of their own, so `app.screenshot` may miss them.
- `app.keyboard.down("alt")` holds a key for the presses and drags that follow, until `up`. For a key that the game itself hears as held, see `mod+shift+7` in `src/try-play.tsx`. `keyboard.press` reaches only shortcuts and fields; for a key that a view hears through `onKeyDown`, see `presses` in `src/try-preferences.tsx`. A wheel cannot be turned in a window test on Linux.
- Never open the system's own file dialog in a test.
- Take one picture at a small size (1000 by 640) as well.
- Always go through `bin/hidden`, so no window opens on the user's screen.
- Only stop programs you started yourself.
