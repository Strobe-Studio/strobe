---
name: verify
description: Use before saying any change to Strobe is finished, and to take screenshots of the window.
---

# Checking your work

1. `cargo test -q` for the engine.
2. `nsh check` for the window's types.
3. `scripts/test.sh` for everything. It opens the real window on a copy of the example, without sound, and leaves pictures in `.nsh/shots/`.
4. **Look at the pictures.** A passing test does not notice clipped text or a panel in the wrong place.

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
STROBE_MUTE=1 STROBE_PROJECT=/some/temporary/folder scripts/hidden.sh nsh test --target linux Something.test.tsx
```

- The third argument of `test` is its time limit in milliseconds. The default is 30 seconds.
- A test file cannot import `strobe-native` or see the app's variables. Test through the window.
- Take one picture at a small size (1000 by 640) as well.
- Always go through `scripts/hidden.sh`, so no window opens on the user's screen.
- Only stop programs you started yourself.
