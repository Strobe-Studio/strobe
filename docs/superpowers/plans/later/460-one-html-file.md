# One .html file that opens with a double click
<!-- dangle: depends=450 -->

Read first: `AGENTS.md`, `docs/design/publish.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

`strobe publish <folder> --to html` writes `published/<Name>.html`: player and game in one file that works from disk, from an e-mail or a stick, without internet and without a server. Then the whole web part is measured with a real, large animation.

The player in it is the one `web_player` (440) chooses: a game whose text changes makes the page about 800 KB larger, since base64 grows by a third and nothing unpacks the page itself.

Files: new `crates/strobe-publish/src/html.rs`; `crates/strobe-publish/src/lib.rs`, `Cargo.toml`; `crates/strobe-cli/src/main.rs`; `crates/strobe-web/js/tag.js`, `js/player.js`; new `crates/strobe-web/tests/file.mjs`; `docs/design/publish.md` (the measured numbers); `README.md`.

## What browsers allow

Tried in Chromium 159 on a `file://` page: `WebAssembly.instantiate` with bytes works, `fetch` of a `data:` address works, `fetch` of a neighbouring file fails, `import()` of a `blob:` address works, also when that imports another `blob:`; imports from files fail; WebGL 2, `DecompressionStream`, `localStorage`, IndexedDB and custom elements work; `audioWorklet.addModule` with a `blob:` fails. `isSecureContext` is true and the origin is `null`. So everything is in the page, nothing is fetched, and no worklet is used.

## The page

```html
<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>First bounce</title>
<style>html,body{margin:0;height:100%;background:#fde7c3}body{display:grid;place-items:center}strobe-player{max-height:100vh}</style>
</head><body>
<strobe-player src="#game"></strobe-player>
<noscript>This game needs JavaScript.</noscript>
<script type="application/x-strobe" id="game">U1RST0JF…</script>
<script>/* strobe.js */</script>
</body></html>
```

- `src="#name"` means: the bytes are in the element with that id, as base64. Decode them in pieces of 1 MB of text with `atob`, giving the engine each piece and letting the page breathe in between (`await new Promise(requestAnimationFrame)`), so that the first picture of a 9 MB page shows before all is decoded. Free the text afterwards (`element.remove()`).
- The game comes before the player's script in the file, so the script finds it complete.
- Inside a script element the text `</script` and `<!--` would end or change it. Base64 has neither. In `strobe.js` itself make sure of it: `html.rs` replaces `</script` by `<\/script`, and a test in `scripts/web.sh --check` fails if `strobe.js` contains `<!--`.
- The page's language: `lang` only when `strobe.yaml` has one (an entry in `SETTINGS`, 062, only for the project); the example shows the default.
- The icon, when the project has one, as a `data:` address in `<link rel="icon">`.
- File name: the project's name without `\ / : * ? " < > |` and control characters, trimmed, at most 80 characters, not ending in a dot; "Game" when nothing is left.

Write with a `BufWriter` and base64 in pieces (crate `base64 = "0.23"`, MIT or Apache-2.0). Print the size, and over 25 MB: "This page is 41 MB. Many mail programs refuse files over 25 MB."

## Tests (`tests/file.mjs`, with the browser helper of 430)

- The page of a copy of `first-bounce`, opened as `file://…`, in a folder with a space and an umlaut in its name: first picture, tap, the frame goes up, the sound is set to start. **No request at all**: turn on `Network.enable` and count; only the page itself and `blob:` or `data:` addresses may appear.
- The same without internet (`Network.emulateNetworkConditions` with `offline: true`).
- A project called `Tom & </script><b>`: the title is right and the page works.
- A game of 30 MB made of noise: the first picture shows before the last byte is decoded. (Put the noise in `rest`.)
- In Rust: file names; the base64 in the page decodes to the same bytes.

## Measuring with a real one

If `~/Projects/ultimate-showdown` exists: **copy it** to a temporary folder first and work on the copy; the original is only read. Publish the copy as `web` and `html` in a release build. In the browser of 430, at 1280 by 960:

| What | Expected |
|---|---|
| `game.strobe` | about 6.2 MB |
| The page, with the small player (that film has no text that changes) | about 8.6 MB |
| First picture, page from disk | under 1.5 seconds |
| First picture over 10 Mbit/s (`Network.emulateNetworkConditions`), as `web` | under 2 seconds, long before all has arrived |
| A frame, engine only | 0.3 ms on average, under 30 ms the worst |
| Memory of the engine | under 200 MB |

Take pictures at 0:10, 0:47 and 2:30 and compare them with `strobe render` of the same frames, by the rule in `tests/pictures.mjs`. Write the numbers into "Measured" in `docs/design/publish.md`. Without a graphics card the speed of drawing itself says little; say so. If a number is far off, find out why and report it; fix it here only when it is a small mistake of ours.

These measurements are not part of the gate, and nothing of that film goes into this repository: no picture, no name of a character, no file.

## Left out

Splitting a page over several files, code in the page (525 adds it and its own test from `file://`), Firefox and Safari: they cannot be tried here. Put them in your report as "to try by hand", with the page's path.

## When you are done

- Quick check while working: `cargo test -q -p strobe-publish && node --test crates/strobe-web/tests/file.mjs`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/web.sh --check && node --test crates/strobe-web/tests/`
