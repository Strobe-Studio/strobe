# Games with code in the browser
<!-- dangle: depends=522 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/publish.md`.

## Goal

`strobe publish --to web` and `--to html` work for a project with TypeScript. The browser runs the code itself, over the same `strobe.js` library and the same `World` as QuickJS, with mouse, touch and keys.

Files: `crates/strobe-publish/src/collect.rs`, new `src/code.rs`, `Cargo.toml`; `crates/strobe-web/Cargo.toml`, `src/lib.rs`, new `src/game.rs`, new `js/game.js`, `js/player.js`; `crates/strobe-web/size.json`; new `crates/strobe-web/tests/game.mjs`; `scripts/web.sh`.

## In game.strobe

`needs` gets `"code"`. One more file, `code.json`, among the ready parts:

```json
{ "modules": [ { "name": "logic/score", "needs": [], "code": "…" }, { "name": "library/Ball", "needs": ["logic/score"], "code": "…" } ],
  "classes": { "library/Ball.clip.json": "library/Ball" } }
```

From `strobe_code::program` (510), in its order. Comments are taken out and runs of spaces made one, **but line breaks stay**, so that a line number still fits. Use the parser's own list of comments, not a search through text. With anything in `wrong`, publishing stops and prints all of it as `path:line:column says`. The warning of 410 goes away.

## The engine's side: game.rs

`strobe-web` depends on `strobe-game` without `quick`. A game with `code`, or with `calls`, `press` or a clip with the label `up`, runs through `World`; all else plays as before, with the line to drag. More functions in the way of 420:

| Function | Does |
|---|---|
| `world(scene)` | opens a `World` on a scene (text through `room`) |
| `num(id: u32, prop: u32) -> f64`, `set_num(id, prop, to: f64) -> i32` | the fast calls |
| `ask(at, len)` | `strobe_game::host::ask`: text in, text answer |
| `input(at, len)` | what came in, as JSON, for the next step |
| `step()` | text answer: the news |
| `paint_world(width, height) -> i32` | as `paint`, through `living` |

`Files` for `World` reads from the `Reader`. A scene that code goes to and that has not arrived: the change waits, the last picture stays, and the thin line shows progress. `add` of a clip not there yet: `World::add` works, since scenes and clips are small and packed before art; its drawings join in. Put all `.clip.json` files into `ready` for a game with code.

## The browser's side: game.js

```js
export class Game {
  static async open(engine, code, tell)   // tell({kind, text, path, line, column})
  step(input); get scene()
}
```

- `crates/strobe-game/js/strobe.js` is put into the published `strobe.js` by `scripts/web.sh`: one source, two engines. `host` is made from the functions above.
- **Loading modules.** `"strobe"` first: a small module text that takes the library's `api` from `globalThis[key]` with a random key for this player and exports each name (`export const { Clip, Scene, … } = …`). Make a `blob:` address of it. Then the modules in order: replace `"strobe:x"` by the address of `x` (they are there already, that is why 510 forbids rings), add `\n//# sourceURL=library/Ball.ts` at the end so errors name the file, make a blob, `import()` it. The replacing goes by the exact words with quotes that 510 wrote.
- A site's rules (CSP) may forbid `blob:` scripts: "This site does not let the game's code run. Show it in an iframe from its own address."
- Free the addresses after loading.
- **Errors:** `error.stack` in Chromium, Firefox and Safari have three forms. One function `place(stack)` with a test for each form, written from documentation for the two you cannot try. In a published game: `console.error("library/Ball.ts:12 …")`, that call is skipped, the game goes on. No message on the page, except when it cannot start.
- There is no limit on time in a browser; it has its own.

## Steps and pictures

In `player.js`: `requestAnimationFrame` adds the time passed; for each full `1/step` one `step`; at most a quarter of a second is caught up, the rest is dropped. Then one `paint_world`. **Between two steps for one picture, what waits for a promise must run** (522): go on with the next step from a `MessageChannel` message, not in a plain loop. One step alone needs nothing: what waits runs when the call ends. Hidden or out of sight: nothing runs. The game starts with the first tap when it has any sound in the pack, as in 450; without sound at once.

## Mouse, touch, keys

- Pointer events on the canvas, with `setPointerCapture`; places turned into the scene's coordinates through the fitted picture. `touch-action: none` only while a game with code plays, so that a film on a page does not stop scrolling. Every `pointerdown` and `up` is a `Finger` in the list, so quick taps are kept. `pointercancel` counts as leaving, not as a press.
- Keys by `event.code` (`KeyA`, `ArrowLeft`, `Space`, `Digit1`), turned into the names of `Key`; both Shift keys are `shift`. Only with the focus, and `preventDefault` only for keys the game may use, never with Ctrl, Alt or Cmd held. Losing the focus lets all keys go. `typed` from `event.key` when it is one character.
- A press may open a link: `window.open(address, "_blank", "noopener")`, called inside the event: step at once when a finger goes up, instead of at the next picture, or the browser blocks it.
- The pointer's look: a hand over what reacts.

## For screen readers

After a step in which `World::buttons` changed: one real `<button>` for each, invisible, at its place in the shadow root, with `says` as its text and `disabled` for `off`. Clicking it presses. Tab goes through these; so the page's own Tab and the game's chosen button are the same thing: focusing one chooses it in the game. After the last, Tab leaves the player. The canvas has `role="img"` and the game's name.

## Tests

`tests/game.mjs`, with a small game made by the test: a title with one button that has `press: goto`, a level with a `Ball.ts` that uses `logic/score.ts` and has three `await this.to(…)` in a row, and a text that shows the score.

- As `web` and as `html` from `file://`: press the button with the real mouse, hold the right arrow, the ball moves by `speed`; the scene is `level-1`.
- The same input for 300 steps in QuickJS (a Rust test writes the places of all nodes to a file) and in the browser gives equal numbers to 9 digits. **This is the most important test:** it holds the two engines together.
- An error in `onPress`: the console has `library/Ball.ts:12`, and the game goes on.
- Two games on one page have their own `logic` values.
- Touch: two fingers, a cancelled one.
- Tab, Enter; the invisible buttons' names.
- A page with `Content-Security-Policy: script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'`: the sentence.
- Speed: 1,000 clips with `update`, printed: under 4 ms a step.
- `size.json` has the new numbers for all four files, and the report says by how much each grew, the engine and the JavaScript apart.

## Size

The browser runs the code itself, so **no QuickJS** comes along: `cargo tree -p strobe-web` must show no `rquickjs` and no `strobe-code`; add both to `scripts/web.sh --check`. New are only `World` with its calls and the library `strobe.js` of `strobe-game`. Expect 25 to 45 KB in all, packed (a guess, nothing was measured); over 60 KB find out why. A game's own code is in `game.strobe` and does not count. Whether a project has code does not choose the player: only text does. 415's rule for text that code can reach must still hold; go through it with what code can do now.

The larger player has little room: 760 KB, 60 for songs (355), and this. If it goes over its limit, do not raise it: stop and say by how much.

## Left out

Code in programs (527), gamepads and sound from code (535), saving (545), shrinking names in code.

## When you are done

- Quick check while working: `scripts/web.sh --check && node --test crates/strobe-web/tests/game.mjs`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
