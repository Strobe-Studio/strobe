# strobe.js: the tag, loading and playing on a page
<!-- dangle: depends=430 -->

Read first: `AGENTS.md`, `docs/design/publish.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

One file, `strobe.js`, that a page adds to show games: `<strobe-player src="game.strobe">`. It loads, shows the first picture early, plays, fits its place, and works on sites that strip unknown tags. `strobe publish --to web` writes the folder. Sound comes in 450.

Files: new `crates/strobe-web/js/player.js`, `js/tag.js`, `js/looks.css.js`; `scripts/web.sh` (puts it together); new `crates/strobe-publish/src/web.rs`, `src/index.html`; `crates/strobe-cli/src/main.rs`; `crates/strobe-web/size.json`; new `crates/strobe-web/tests/page.mjs`.

## One file

`scripts/web.sh` makes `dist/web/strobe.js`: a classic script (no `type="module"` needed), one function around everything, holding the JavaScript files, the shaders, and the WebAssembly packed with raw deflate and written as base64. There is no bundler: the files are written as plain modules that import only each other; the script (a few lines of Python or Node are fine, both only for our build) puts them in order, and takes out the `import` and `export` words. Keep to `export class`, `export function`, `export const` and `import { a, b } from "./x.js"`, so that this stays simple. No minifier: comments and leading spaces are removed, no more.

**Two of them:** `dist/web/strobe.js` around `strobe.wasm`, and `dist/web/strobe-text.js` around `strobe-text.wasm` (420). All else in them is the same.

At start: base64 to bytes, `DecompressionStream("deflate-raw")`, `WebAssembly.compile` once for the page, one instance for each player. Not `compileStreaming`: there is nothing to stream, and the page may be a local file.

Give `size.json` an entry for each (packed with gzip, as a server sends it), with the same limits: 450,000 for `strobe.js`, 1,000,000 for `strobe-text.js`. Base64 of packed bytes grows by about 1 % after gzip.

How `strobe-publish` gets the file: `fn player(name: &str) -> Result<Vec<u8>, String>` looks in the folder `STROBE_PLAYERS`, then in `players/` beside the running program, then in `dist/web` of the source folder (`env!("CARGO_MANIFEST_DIR")`, debug and tests only). Not found: "The web player is missing. Build it with scripts/web.sh, or install Strobe again."

**Which one:** `pub fn web_player(index: &Index) -> Result<Vec<u8>, String>` takes `strobe-text.js` when `needs` has `"text"`, else `strobe.js`. In what is published it is **always called `strobe.js`**, so pages, guides and links are the same for every game. Never ask, no option. The output says it with 415's reason: "Player: 160 KB" or "Player: 770 KB, because score in scenes/level.scene.json changes while it plays."

A site that shows several games with one `strobe.js` needs the larger one as soon as one of them has such text; it plays the others too. The small one then says 420's sentence in that game's place, and the README tells what to do: take `strobe.js` from that game's folder.

## Becoming a player

`tag.js`:

1. `customElements.define("strobe-player", …)`, unless it is defined already (the script may be on a page twice).
2. When the page is read, and through one `MutationObserver` for what comes later, each element with `data-strobe="address"` and each `<a href="….strobe">` without `download` gets a `<strobe-player>` inside itself (the link: in its place, keeping the link in the player's menu). Each only once.
3. Attributes, also as `data-…` in case 2: `src`, `width`, `height`, `autoplay` (`auto`, the default: by itself when it has no sound; `off`), `controls` (`auto`: for something without code; `on`; `off`), `captions` (`on`).
4. Size: the shape of the game's stage. `display: block; width: 100%; max-width: 100%; aspect-ratio` from the index as soon as it is known, 16 to 9 before. `width` and `height` win when given. It lives in a shadow root, so the site's styles do not reach in.
5. Methods and events for the site: `play()`, `pause()`, `frame`, `playing`, `muted`, events `ready`, `play`, `pause`, `end`, `error`.

## Loading and playing

`player.js`, a class `Player` that takes the element's canvas and a source: an address, or bytes (460 needs that).

- `fetch(src)`, then `body.getReader()` and `engine.take` piece by piece. A thin line at the bottom shows `progress`. At `state & 2`: `begin`, paint frame 1. **Loading goes on while it plays.**
- Nothing is fetched until the element comes within one screen of being seen (`IntersectionObserver`).
- Time: `requestAnimationFrame`; the frame comes from the clock, as in `ext/strobe-native/src/stage.rs`, so a slow computer skips pictures and stays in time. Paint only when the frame changed or the size did.
- Stops when the tab is hidden (`visibilitychange`) or less than a tenth of it can be seen, and goes on after.
- Canvas pixels: size on the page times `devicePixelRatio`, at most 3840 on the long side, through a `ResizeObserver`. Paint again in the same step as resizing, or it flickers.
- Something with no code and more than one frame repeats, as in the editor.
- `prefers-reduced-motion`: does not start by itself.

**What one sees.** Before it starts: the first picture and a round play button in the middle (when it must be tapped, see 450, or `autoplay` is `off`). Controls: one thin row at the bottom that fades after 2 seconds without movement: play, a line to drag, time, captions if there are any, sound if there is any, full screen. Plain shapes drawn as SVG in the script, dark see-through background, one accent colour `#ffcf3f`, 44 pixels high for fingers. For something with code (525): only full screen and sound, in a corner, shown when the pointer moves near.

Captions: a `<div>` under the picture's lower edge, with `aria-live="off"`, white on `#000a`.

Keys while it has the focus: space plays, left and right move by a second, `f` full screen, `m` sound, `c` captions. With code these are left to the game.

Errors are sentences in the player's place: "This game could not be loaded (404)."; the messages of `strobe-pack`; "This browser cannot show it: it has no WebGL 2." A page opened from disk that points to a file gets: "Browsers do not let a page read files beside it. Publish it as one file instead."

## strobe publish --to web

`published/web/` with `game.strobe`, `strobe.js` and `index.html`: the title, `<meta name="viewport">`, a page in the game's background colour with the player in the middle, as large as fits. `--zip` writes `published/<id>-web.zip` as well, with the files at its top, as games sites want them (crate `zip`, MIT, with only `deflate`). Texts in the HTML are escaped (`&`, `<`, `"`). Files are replaced one by one; nothing else in the folder is touched.

Then it prints the two ways to use it:

```
published/web   214 KB. Put the folder on your web space.
In a page of your own:
  <script src="strobe.js" async></script>
  <strobe-player src="game.strobe"></strobe-player>
On a site that takes no scripts, show it from your own space:
  <iframe src="https://your.site/index.html" width="960" height="540" allow="fullscreen; gamepad; autoplay"></iframe>
```

## Tests (`tests/page.mjs`, with the browser helper of 430)

- The published folder of `first-bounce` from the test server: the first picture is there; after a tap (450 will change when it starts; use `play()` here) the frame goes up; `pause()` stops it.
- A server that sends the second half of the file only after 1 second: the first picture is shown before that.
- `<div data-strobe="…">` and `<a href="game.strobe">`, one there from the start and one added later, become players, each once. The script on the page twice does no harm.
- Two players on one page do not disturb each other.
- 404, a text file as a game, a page from `file://`: the sentences.
- Hidden by scrolling: no more pictures are made (count calls of `paint`).
- Pictures at 400 and 1600 pixels wide to `.nsh/shots/`. Look at them.
- Published by the command: a game with a fixed title gets the small player, one with `{score}` the large one, both as `strobe.js`; compare with the files in `dist/web`. The large one plays `first-bounce` too. The small one with the `{score}` game shows the sentence.
- In Rust: `index.html` with a name such as `Tom & "Jerry" <3`; the zip's names.

## Left out

Sound, one single file (460), code and keys for games (525), WebGPU, old browsers without `DecompressionStream` (before 2023), a list of games.

## When you are done

- Quick check while working: `scripts/web.sh --check && node --test crates/strobe-web/tests/`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
