# Drawing in the browser with WebGL 2
<!-- dangle: depends=420 -->

Read first: `AGENTS.md`, `docs/design/publish.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A JavaScript file that draws what the engine of plan 420 prepares, with WebGL 2, and looks the same as `strobe-gpu`. The shaders are written once, in WGSL, and translated when the player is built. A test compares the pictures of both.

WebGL 2 alone is on purpose: every browser with WebGPU has it too, and a second way to draw would have to be kept the same as this one (`docs/design/publish.md`).

Files: new `crates/strobe-web/js/board.js`; new `crates/strobe-web/shaders/` (a small crate, see below); `scripts/web.sh`; new `crates/strobe-web/tests/pictures.mjs`, `tests/browser.mjs` (a helper), `tests/scenes/` (test scenes); root `Cargo.toml`.

## Shaders

New crate `crates/strobe-shaders` (Apache-2.0, a program, `publish = false`): reads `crates/strobe-gpu/src/board.wgsl`, `layer.wgsl` and `picture.wgsl` and writes `dist/web/shaders.js`: `export const SHADERS = { board: { vs: "…", fs: "…", names: {…} }, … }`. It uses `naga = { version = "30", features = ["wgsl-in", "glsl-out"] }` (MIT or Apache-2.0, the version `wgpu` already brings), with `naga::back::glsl`, `Version::Embedded { version: 300, is_webgl: true }`. This runs when we build the player, and nothing of it is in the player.

- Leave **off** `WriterFlags::ADJUST_COORDINATE_SPACE`. The board computes places with y up, which is what WebGL shows; and `layer.wgsl` reads textures at the pixel it draws, which is right in both as long as all textures are drawn the same way.
- `naga` renames bindings (for example `_group_0_binding_0_fs`). `ReflectionInfo` from `writer.write()` tells the names of textures and uniform blocks. Write them to `names` by group and binding, and never type such a name in `board.js`.
- In WebGL a texture and its sampler are one. `textureLoad` becomes `texelFetch` and needs none. For `picture.wgsl` set filtering on the texture itself.
- A shader that `naga` cannot translate stops the build with its message.

## board.js

```js
export class Board {
  constructor(canvas)          // throws Error("This browser has no WebGL 2.")
  resize(w, h)                 // pixels
  draw(engine, back)           // engine: the module's exports after paint(); back: [r, g, b] 0 to 1
  lost                         // true after webglcontextlost
}
```

Context: `getContext("webgl2", { alpha: false, antialias: false, depth: false, stencil: false, powerPreference: "high-performance" })`. Follow `Board::draw` in `crates/strobe-gpu/src/lib.rs` step by step: the same levels, the same stencil counting, the same order. `cut` (166) lowers the stencil as `unclip` does, but the depth that is compared stays as it was. Read it first, and the design in `docs/superpowers/plans/020-draw-clips-and-blends.md` (or `done/`).

What is different in WebGL 2:

| wgpu | Here |
|---|---|
| `smooth` + `mask`, 4 samples | One framebuffer with two renderbuffers: `renderbufferStorageMultisample(4, RGBA8)` and `(4, DEPTH24_STENCIL8)`. Use fewer samples if `MAX_SAMPLES` is lower. |
| Resolve at the end of a pass | `blitFramebuffer` from the level's framebuffer into one that holds the texture `flat` (or, for level 0 at the end, into a texture that is then drawn to the canvas; the canvas itself cannot be the target of a multisample blit in all browsers when formats differ) |
| Pipelines | `useProgram`, `colorMask`, `stencilFunc(EQUAL, depth, 255)`, `stencilOp(KEEP, KEEP, INCR or DECR or KEEP)` |
| Blend states | `blendFuncSeparate`: `ALPHA_BLENDING` is `SRC_ALPHA, ONE_MINUS_SRC_ALPHA, ONE, ONE_MINUS_SRC_ALPHA`; premultiplied is `ONE, ONE_MINUS_SRC_ALPHA` for both |
| Uniform buffer with slots | `bufferData` once for the whole picture, `bindBufferRange`; keep to `UNIFORM_BUFFER_OFFSET_ALIGNMENT` |
| 32-bit indices | Built in |

Vertices are 36 bytes: place 2 floats, colour 4, gradient 3. Read the layout from one constant that a Rust test compares with `size_of::<Vertex>()`, so a change of `Vertex` is noticed. Upload with `bufferData(…, STREAM_DRAW)` directly from a view on the engine's memory. Ramps: an `RGBA8` texture 256 wide, one row each. Pictures: when `picture_new()` gives a number, upload its levels with `UNPACK_PREMULTIPLY_ALPHA_WEBGL` **off** (they are multiplied already), and forget textures not drawn for 120 pictures; tell the engine so that it offers them again.

Keep GL state changes few: remember the last program, colour mask, stencil and blend, and set only what differs. The Showdown has frames with 129,000 vertices in one step; that one step is one `drawElements`.

**A lost context** (a laptop sleeps, a driver restarts): `preventDefault` on `webglcontextlost`; on `webglcontextrestored` make everything again, ask the engine for all pictures again, and draw.

Below 1 pixel in width or height: draw nothing.

## Comparing the pictures

`tests/browser.mjs`: finds a browser (`STROBE_BROWSER`, else `chromium`, `google-chrome`, `brave`), starts it with `--headless=new --no-first-run --user-data-dir=<new temporary folder> --remote-debugging-port=0 --use-gl=angle --use-angle=swiftshader --enable-unsafe-swiftshader about:blank`, reads the address from what it prints on stderr, and talks to it with Node's own `WebSocket`: `Page.navigate`, `Runtime.evaluate` with `awaitPromise`, and what the page logs or throws. Tried here: this gives a working WebGL 2 without a graphics card and without a window. It ends the browser it started, also when a test fails. A small server from `node:http` on port 0 gives out `dist/web` and the test's folder. Later plans use the same helper. **Without a browser the tests fail with "No Chromium found. Set STROBE_BROWSER."**, they do not pass.

`tests/pictures.mjs`: for each test scene and a few frames, `strobe render <scene> <out.png> --from N --width 640` makes the picture as `strobe-gpu` draws it, and the page draws the same into a 640 wide canvas and returns `readPixels`. PNGs are read in the page (`createImageBitmap`, then a 2D canvas), so no package is needed. The two may differ:

- by at most 3 in 255 for each colour, for 99 % of the pixels (edges are smoothed a little differently);
- on average by less than 0.5.

On failure write both and the difference to `.nsh/shots/web-*.png` and name them.

The scenes, in `tests/scenes/` as a small project: gradients both ways, clipping two deep, every line style, an outline outside the edge, a see-through line that crosses itself, a half see-through group, every blend mode, a picture with `crisp` and one without, a clip inside a clip, text if there is text by now. Plus `examples/first-bounce` at frames 1, 13 and 30.

Other tests: `resize` ten times does not leak (`gl.getError()` is 0, and the number of live textures as counted by `Board` stays the same); `WEBGL_lose_context` lose and restore, and the picture is right again.

## Left out

The page, the tag, time, sound; WebGPU; a fallback without WebGL 2 other than the error.

## When you are done

- Quick check while working: `scripts/web.sh && node --test crates/strobe-web/tests/`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
