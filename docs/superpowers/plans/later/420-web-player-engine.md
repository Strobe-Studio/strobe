# The web player's engine: the player as WebAssembly
<!-- dangle: depends=415 -->

Read first: `AGENTS.md`, `docs/design/publish.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

`crates/strobe-web` (Apache-2.0): the player as one small WebAssembly file, in two builds, that takes in a `game.strobe` piece by piece and gives back what to draw for a frame. No browser code yet: drawing is 430, the page is 440. A script builds it and a test keeps it small.

**Needs the WebAssembly target.** `rustc --print target-libdir --target wasm32-unknown-unknown` must name a folder that exists. If not: on Arch `sudo pacman -S rust-wasm binaryen`, elsewhere `rustup target add wasm32-unknown-unknown`. You cannot install it yourself; stop and say so.

Files: new `crates/strobe-web/Cargo.toml`, `src/lib.rs`, `LICENSE`, `size.json`, `tests/engine.mjs`; new `scripts/web.sh`; root `Cargo.toml` (a build profile), `scripts/test.sh`, `.gitignore` (`dist/`), `AGENTS.md` (rows and command).

## The crate

`crate-type = ["cdylib", "rlib"]`, dependencies `strobe-player`, `strobe-pack`, `bytemuck`, `serde_json`. `strobe-player` with `default-features = false`, and a feature `text` of this crate, off by default, that turns on `strobe-player/text`. **No `wasm-bindgen`, `web-sys` or `wgpu`.** The page and the engine talk through a few plain functions and shared memory. Tried without text: this gives 148 KB packed, against 371 KB with `wgpu` for WebGPU alone and 1,027 KB with its WebGL fallback, and it needs no tool besides `cargo` (and `wasm-opt` when it is there).

In the root `Cargo.toml`:

```toml
# For what is downloaded with every game: small first, still fast.
[profile.web]
inherits = "release"
opt-level = "s"
lto = "fat"
codegen-units = 1
panic = "abort"
strip = true
```

## Two builds

| File | Text | Expect, packed | Limit |
|---|---|---|---|
| `strobe.wasm` | only what publishing laid out (415) | 150 to 180 KB | 450,000 bytes |
| `strobe-text.wasm` | laid out while it runs, with `parley` | about 760 KB (`parley` alone 609 KB) | 1,000,000 bytes |

Same source, same functions; publishing takes one of them by `needs` (440), and nobody has to choose. The larger one can play every game. The smaller one, given a game whose `needs` has `"text"`, fails in `take` with: "This game has text that changes. It needs the player it was published with." Check this before the list of `strobe-pack`, whose sentence about a newer Strobe would be wrong here.

## The functions

One player for each instance of the module; a page with two games makes two instances. State is one `static` cell (WebAssembly has one thread here). All `#[unsafe(no_mangle)] pub extern "C"`. Every function that takes text or bytes takes a pointer and a length that `room` gave.

| Function | Does |
|---|---|
| `room(len: u32) -> *mut u8` | Memory for the page to write into. The call that takes it also frees it. |
| `take(at: *mut u8, len: u32) -> i32` | The next bytes of the game. 0 fine, -1 error. |
| `state() -> u32` | Bits: 1 index is there, 2 ready to begin, 4 everything is there. |
| `progress() -> f32` | 0 to 1 |
| `said() -> u32` | Length of the last text answer (an error, or JSON); `said_at() -> *const u8` where it is. UTF-8. |
| `about()` | Text answer: `{"game":…,"needs":[…]}` |
| `begin() -> i32` | Opens the start scene. |
| `scene()` | Text answer: `{"path","fps","length","size","background","sounds":[{"src","at","skip",…}],"captions":[…]}` of the open scene |
| `paint(frame: u32, width: f32, height: f32) -> i32` | Prepares the picture, the scene fitted into width by height pixels and centred, with bars in the background colour. |
| `list(what: u32) -> u32`, `list_at(what: u32) -> *const u8` | Number of bytes, and where: 0 vertices, 1 indices, 2 steps, 3 ramps |
| `picture_new() -> i32` | The number of a picture the page does not have yet, or -1. `picture_size(n) -> u64` (w * 65536 + h, levels follow from it), `picture_level(n, level) -> *const u8` |
| `file(at, len) -> i32` | Finds a packed file by name (for sounds). 1 here, 0 not yet, -1 not in the game. The bytes: `file_size() -> u32`, `file_at() -> *const u8` |

Memory may move when it grows, so the page asks for pointers after the call and copies at once. Write that at the top of the file.

**The steps list** is an array of `u32`, so the page need not know Rust's enum: for each `Step` its number, then its values. `0 draw start end`, `1 clip start end`, `2 unclip start end`, `3 push opacity-as-f32-bits blend`, `4 pop`, `5 picture start end number crisp opacity mul×3 add×3` (floats as bits). If `Step` in `paint.rs` has more kinds by now, add them in the same way; `Cut` (166, outlines outside the edge) is one: `6 cut start end`. Write the `match` without `_ =>`, so a new kind of step does not compile until it is added here. Put the function that writes the list in the crate as plain Rust (`pub fn steps(p: &Painter, …) -> Vec<u32>`) so that a normal test can reach it.

Positions: turn pixels into the clip space the shaders want, as `Board::draw` does. Move that line into a small function on `Painter` in `strobe-player` if you can do so without changing `Board`'s behaviour; else repeat it here.

**Parts that are not here yet.** Reading a drawing happens when it is first needed, not all at the start: The Ultimate Showdown has 911 and reading them all takes 0.4 seconds. Before painting a frame, go through what it shows (clips at every depth), read what has arrived and is not in the `Library`, and look at most 1 second of frames ahead, 4 ms of work for each picture. A drawing that has not arrived is left out of the picture and tried again next time; a broken one is said once and left out.

`paint` with frame 0 or past the end: clamp. A game with a `needs` this build does not know fails in `take` with the message from `strobe-pack`.

A panic must not leave the page without an answer: `std::panic::set_hook` stores the message for `said`, and the page treats a WebAssembly trap as "The player stopped: …".

## scripts/web.sh

1. `cargo build -p strobe-web --profile web --target wasm32-unknown-unknown`, copy the result, then the same with `--features text`: both have the same name in `target`.
2. If `wasm-opt` exists: `wasm-opt -Os` with `--enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-multivalue --enable-reference-types`. If not, say so and copy the file.
3. Result: `dist/web/strobe.wasm` and `dist/web/strobe-text.wasm`.
4. Prints both sizes, as they are and packed with `gzip -9`.
5. When the target is missing, it ends with the sentence from the top of this plan.

## The size test

`crates/strobe-web/size.json`: `{ "strobe.wasm": { "size": 0, "limit": 450000 }, "strobe-text.wasm": { "size": 0, "limit": 1000000 } }`, in bytes after `gzip -9`, filled in by you with what you measure. `scripts/web.sh --check` fails when a file is more than 3 % larger than its number ("strobe.wasm grew from 171,000 to 190,000 bytes. If that is worth it, run scripts/web.sh --record.") or over its `limit`. `--record` writes the new numbers, never a limit. Without `wasm-opt` compare nothing and print "Size not checked: wasm-opt is missing." If the small one is above 200 KB or the large one above 800 KB, find out what fills it (`cargo tree -e normal`, `wasm-opt --metrics`) and say so in your report; do not remove abilities.

`scripts/test.sh` runs `scripts/web.sh --check` and then `node --test crates/strobe-web/tests/` when `node` exists. Node is a tool for our tests only.

## Tests

`tests/engine.mjs` (Node, no packages; `node:test`). It starts from a `game.strobe` that `cargo run -q -p strobe-cli -- publish <copy of examples/first-bounce> --to strobe` makes in a temporary folder.

- Loads `dist/web/strobe.wasm`, gives the game in pieces of 1,000 bytes: `state` goes from 0 to 1 to 3 to 7.
- `paint(1, 1280, 720)` gives vertices and exactly one draw step whose range is all indices; frame 13 differs from frame 1; painting frame 1 again gives the same bytes as before.
- Both builds: the same game gives the same bytes of vertices. A game with a fixed title plays in both. One with `{score}` plays in `strobe-text.wasm`, and in `strobe.wasm` gives the sentence.
- The ball's colour `#ef4444` is among the vertices.
- `file("audio/bounce.wav")` starts with `RIFF`.
- Text that is no game: -1, and `said` is "This is not a Strobe game."
- A game cut in the middle: `ready` is there, painting works, nothing traps.

In Rust: the steps list of a scene with a group, a blend mode and a picture, value by value. `cargo tree -p strobe-web` shows neither `wgpu` nor `strobe-core`, and without the feature neither `parley` nor `skrifa`; test it in `scripts/web.sh --check`.

By hand: the Showdown (plan 410 says how to make its `game.strobe`), all frames in a loop at 1920 wide. Tried before: 0.25 ms a frame on average, 24 ms the slowest. Say your numbers.

## Left out

Anything in a browser, sound, code.

## When you are done

- Quick check while working: `scripts/web.sh --check && node --test crates/strobe-web/tests/`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
